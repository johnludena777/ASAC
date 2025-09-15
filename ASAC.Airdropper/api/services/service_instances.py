
from airdropper.near import ParasWatcher, get_near_account, NftViewer, DwcApi, Ft, NearUtil
from airdropper.user_listing_tracker import UserListingTracker, FakeAirdropperUserListingTracker
from airdropper.config import Config, FirestoreConfig, NearConfig, AirdropperConfig
from airdropper.cloud.firestore import firestore_client_factory
from airdropper.storage import TokenAirdropStorage

from .airdropper import AirdropperSerivce

config = Config()\
    .add_env_variables("API_")

firestore_config = config.resolve(FirestoreConfig, "firestore")
firestore_client = firestore_client_factory(firestore_config)
near_config = config.resolve(NearConfig, "near")
airdropper_config = config.resolve(AirdropperConfig, "airdropper")

account = get_near_account(near_config)
dwc_api = DwcApi()
storage = TokenAirdropStorage(
    firestore_client.collection(firestore_config.collection_id))
ft = Ft(airdropper_config.ft_contract_id, account)
util = NearUtil(account)
user_listing_tracker = UserListingTracker(dwc_api, storage, ft, util)

airdropper_service = AirdropperSerivce(user_listing_tracker)
