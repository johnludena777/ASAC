from firebase_admin.firestore import firestore
from .models import CollectionState, UserState


class TokenAirdropStorage:
    collection_state_name = "collection_state"
    collection_state_points = "collection_state_points"
    user_scores_name = "user_scores"

    def __init__(self, collection: firestore.CollectionReference):
        self._collection_state = collection.document(
            self.collection_state_name)
        self._user_scores = collection.document(
            self.user_scores_name)

    def save_collection_state(self, collection_state: CollectionState):
        self._collection_state\
            .set({"last_updated": collection_state.recorded_at})
        self._collection_state\
            .collection(self.collection_state_points)\
            .document(str(collection_state.recorded_at))\
            .set({
                collection_id: {
                    token_id: {
                        "owner_id": token.owner_id,
                        "is_listed": token.is_listed,
                        "is_staked": token.is_staked,
                        "listing_last_updated": token.listing_last_updated
                    }
                    for token_id, token in tokens.items()
                }
                for collection_id, tokens in collection_state.token_states.items()
            })

    def get_last_updated(self) -> int:
        doc = self._collection_state.get()
        if not doc.exists:
            return 0
        return doc.to_dict()["last_updated"]

    def save_user_scores(self, scores: dict[str, UserState]):
        self._user_scores.set({
            user_id: {
                "balance": str(state.balance),
                "storage_paid": state.storage_paid
            }
            for user_id, state in scores.items()
        })

    def get_user_scores(self) -> dict[str, UserState]:
        doc = self._user_scores.get()
        if not doc.exists:
            return {}
        return {
            user_id: UserState(
                account_id=user_id,
                balance=int(state.get("balance", 0)),
                storage_paid=int(state.get("storage_paid", False))
            )
            for user_id, state in doc.to_dict().items()
        }

    def clear_users_score(self, account_ids: list[str]):
        self._user_scores.set({
            account_id: {"balance": "0"}
            for account_id in account_ids
        }, merge=True)

    def mark_users_as_paid(self, user_ids: set[str]):
        self._user_scores.set({
            user_id: {
                "storage_paid": True
            }
            for user_id in user_ids
        }, merge=True)
