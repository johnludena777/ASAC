from dataclasses import dataclass


@dataclass
class FirestoreConfig:
    sa_file: str
    project_id: str
    collection_id: str


@dataclass
class NearConfig:
    account_id: str
    provider_url: str
    private_key: str


@dataclass
class AirdropperConfig:
    ft_contract_id: str
