from near_api.account import Account, ViewFunctionError
from requests import ReadTimeout
from .helper import retriable


class ParasWatcher:
    def __init__(self, account: Account):
        self._account = account

    @retriable(exceptions=(ReadTimeout,))
    def get_market_data(self, contract_id, token_id):
        try:
            return self._account.view_function(
                "marketplace.paras.near",
                "get_market_data",
                {"nft_contract_id": contract_id, "token_id": token_id})
        except ViewFunctionError:
            return None

    @retriable(exceptions=(ReadTimeout,))
    def get_seed_info(self, contract_id):
        try:
            return self._account.view_function(
                "staking.paras.near",
                "get_seed_info",
                {"seed_id": contract_id})
        except ViewFunctionError:
            return None
