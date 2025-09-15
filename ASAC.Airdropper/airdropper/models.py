from dataclasses import dataclass


@dataclass
class StoredTokenState:
    token_id: str
    owner_id: str
    is_listed: bool
    is_staked: bool
    listing_last_updated: int


@dataclass
class CollectionState:
    recorded_at: int
    token_states: dict[str, dict[str, StoredTokenState]]


@dataclass
class UserState:
    account_id: str
    balance: float
    storage_paid: bool
