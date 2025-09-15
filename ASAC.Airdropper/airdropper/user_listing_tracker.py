from typing import Optional
from .near import DwcApi
from dataclasses import dataclass, replace
import time
from .models import StoredTokenState, CollectionState, UserState
from .storage import TokenAirdropStorage
from .near import Ft, NearUtil


@dataclass
class TokenState:
    token_id: str
    listing_price: Optional[float]
    listing_last_updated: Optional[int]
    owner: str
    is_staked: bool
    last_sale_price: Optional[float]
    last_sale_time: Optional[int]


class UserListingTracker:
    rate_per_day = 1 * 10 ** 24
    milliseconds_per_day = 24 * 60 * 60 * 1000

    def __init__(self,
                 api: DwcApi,
                 storage: TokenAirdropStorage,
                 ft: Ft,
                 util: NearUtil):
        self._api = api
        self._storage = storage
        self._ft = ft
        self._util = util

    def _get_score(self, collection_id: str, token: StoredTokenState, now: int, previous_update: int) -> float:
        if token.is_listed:
            return 0
        multiplier = 30 if collection_id == "antisocial-ape-club-fabled-apes-by-asacnear" else 3

        return int((now - previous_update) / self.milliseconds_per_day * self.rate_per_day * multiplier)

    def _get_last_recorded_time(self) -> int:
        return self._storage.get_last_updated()

    def _get_current_scores(self) -> dict[str, UserState]:
        return self._storage.get_user_scores()

    def _save_collection_state(self, collection_state: CollectionState):
        self._storage.save_collection_state(collection_state)

    def _save_user_scores(self, user_scores: dict[str, UserState]):
        self._storage.save_user_scores(user_scores)

    def _get_token_state(self, collection_id) -> dict[str, StoredTokenState]:
        tokens = list(map(lambda d: TokenState(**d),
                      self._api.get_pricing(collection_id)["tokens"].values()))

        return {
            token.token_id: StoredTokenState(
                token_id=token.token_id,
                owner_id=token.owner,
                is_listed=token.listing_price is not None,
                is_staked=token.is_staked,
                listing_last_updated=token.listing_last_updated
            )
            for token in tokens}

    def update_state(self):
        collections = ["asac.near",
                       "antisocial-ape-club-fabled-apes-by-asacnear"]

        now = int(time.time() // 60) * 60 * 1000

        print("Updating state", now)

        last_recorded_time = self._get_last_recorded_time() or now

        print("Last recorded time", last_recorded_time)

        token_states_by_collection = {
            collection_id: self._get_token_state(collection_id)
            for collection_id in collections
        }

        print("Token states fetched", len(token_states_by_collection))

        self._save_collection_state(CollectionState(
            recorded_at=now,
            token_states=token_states_by_collection
        ))

        print("Collections states saved")

        tokens_scores = [
            (self._get_score(collection_id, token,
             now, last_recorded_time), token.owner_id)
            for collection_id, tokens in token_states_by_collection.items()
            for token_id, token in tokens.items()
        ]

        score_increase_per_user: dict[str, float] = {}

        for score, owner_id in tokens_scores:
            score_increase_per_user[owner_id] = score_increase_per_user.get(
                owner_id, 0) + score

        print("Current scores calculated")

        user_states = self._get_current_scores()

        print("Fetched user states")

        for user_id, score in score_increase_per_user.items():
            user_state = user_states.get(user_id, UserState(user_id, 0, False))
            user_states[user_id] = replace(
                user_state, balance=user_state.balance + score)

        print("User states updated", len(score_increase_per_user))

        self._save_user_scores(user_states)

        print("User scores saved")

    def airdrop(self):
        user_states = self._get_current_scores()

        user_scores = {
            owner: state.balance
            for owner, state in user_states.items()
            if state.balance > 0
        }

        total_to_send = sum(user_scores.values())

        total_supply = int(self._ft.get_balance_of_self()["result"])

        assert total_to_send <= total_supply, "Not enough token to pay everyone"

        users_with_unpaid_storage = set()
        users_withdrew_storage = set()

        for user, state in user_states.items():
            if state.balance <= 0:
                continue
            balance = self._ft.storage_balance_of(user)
            if balance is not None:
                continue

            if state.storage_paid:
                users_withdrew_storage.add(user)
            else:
                users_with_unpaid_storage.add(user)

        if any(users_with_unpaid_storage):
            own_balance = self._util.get_account_balance()
            assert len(users_with_unpaid_storage) * \
                self._ft.storage_deposit_amount < own_balance, "Not enough near to pay storage deposit"

            for account_id in users_with_unpaid_storage:
                print("Paying storage deposit", account_id)
                self._ft.storage_deposit(account_id)

            self._storage.mark_users_as_paid(users_with_unpaid_storage)

        to_be_paid: list[tuple[str, int]] = []

        for account_id, amount in user_scores.items():
            if amount <= 0:
                continue
            if account_id in users_withdrew_storage:
                print("Account withdrew storage:", account_id)
                continue
            to_be_paid.append((account_id, amount))

        for i in range(0, len(to_be_paid), self._ft.max_batch_size):
            pay_batch = to_be_paid[i:i + self._ft.max_batch_size]
            print("send", pay_batch)
            transfer = self._ft.ft_transfer_batch(
                [(account_id, amount, None) for account_id, amount in pay_batch])
            if transfer:
                print("transaction", transfer["receipts_outcome"][0]["id"])
            else:
                print("Transfer may have failed!")

            self._storage.clear_users_score(
                [account_id for account_id, _ in pay_batch])


class FakeAirdropperUserListingTracker(UserListingTracker):
    def _get_current_scores(self) -> dict[str, UserState]:
        decimals = self._ft.get_decimals()

        def _normalise(val, precision=8):
            return int(val * 10 ** precision) * 10 ** (decimals - precision)
        return {
            # f"user{i}.userpool.aslabs.testnet": UserState(f"user{i}.userpool.aslabs.testnet", _normalise(10), False)
            # for i in range(251)
            user: UserState(user, _normalise(1), False)
            for user in [
                "tituszban.near",
                "fiftycent.near",
                "thefreeman42.near",
                "neekz.near",
                "rockyyy.near"
            ]
            # Storage deposit already paid
            # "user0.experiments.aslabs.testnet": UserState("user0.experiments.aslabs.testnet", 5, False),
            # Storage deposit not paid
            # "user1.experiments.aslabs.testnet": UserState("user1.experiments.aslabs.testnet", 5, False),
            # Storage deposit paid and withdrew
            # "user2.experiments.aslabs.testnet": UserState("user2.experiments.aslabs.testnet", 5, True),
        }
