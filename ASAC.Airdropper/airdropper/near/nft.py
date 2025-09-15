from near_api.account import Account, ViewFunctionError


class NftViewer:
    def __init__(self, account: Account):
        self._account = account

    def get_token(self, contract_id: str, token_id: str):
        try:
            return self._account.view_function(
                contract_id,
                "nft_token",
                {"token_id": token_id}
            )
        except ViewFunctionError:
            return None
