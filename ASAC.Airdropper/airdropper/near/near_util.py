from near_api.account import Account, ViewFunctionError


class NearUtil:
    def __init__(self, account: Account):
        self._account = account

    def get_account_balance(self):
        self._account.fetch_state()
        return int(self._account.state["amount"])
