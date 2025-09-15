import argparse
import json
from .near import ParasWatcher, get_near_account, NftViewer, DwcApi, Ft, NearUtil
from .listing_indexer import ListingIndexer
from .user_listing_tracker import UserListingTracker, FakeAirdropperUserListingTracker
from .config import Config, FirestoreConfig, NearConfig, AirdropperConfig
from .cloud.firestore import firestore_client_factory
from .storage import TokenAirdropStorage

parser = argparse.ArgumentParser(description='ASAC Airdropper')
parser.add_argument('--config', help='path to the config file')

args = parser.parse_args()


config = Config()\
    .add_env_variables("ASAC_")
if args.config:
    config.add_file(args.config)

firestore_config = config.resolve(FirestoreConfig, "firestore")
firestore_client = firestore_client_factory(firestore_config)
near_config = config.resolve(NearConfig, "near")
airdropper_config = config.resolve(AirdropperConfig, "airdropper")

account = get_near_account(near_config)
paras = ParasWatcher(account)
viewer = NftViewer(account)
indexer = ListingIndexer(paras, viewer)
dwc_api = DwcApi()
storage = TokenAirdropStorage(firestore_client.collection(firestore_config.collection_id))
ft = Ft(airdropper_config.ft_contract_id, account)
util = NearUtil(account)
user_listing_tracker = UserListingTracker(dwc_api, storage, ft, util)
fake_user_listing_tracker = FakeAirdropperUserListingTracker(dwc_api, storage, ft, util)


def get_tokens():
    tokens = indexer.get_all_token_status()
    with open("tokens.json", "w") as f:
        json.dump(tokens, f)
    return tokens
    with open("tokens.json") as f:
        return json.load(f)


def compare_tokens():
    pricing_tokens = dwc_api.get_pricing("asac.near")["tokens"]
    tokens = get_tokens()

    for i, token in tokens.items():
        p = pricing_tokens.get(str(i))
        if not token["nft"]:
            continue
        if not p:
            print("Not found:", i)
            continue

        if token["nft"]["owner_id"] == p["owner"] or (token["nft"]["owner_id"] == "staking.paras.near" and p["is_staked"]):
            continue

        print("mismatch", i)

    print(tokens)


def main(): 
    # user_listing_tracker.update_state()
    fake_user_listing_tracker.airdrop()


if __name__ == "__main__":
    main()
