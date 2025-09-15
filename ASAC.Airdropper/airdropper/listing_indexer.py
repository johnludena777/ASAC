from .near import ParasWatcher, NftViewer


class ListingIndexer:
    contract_id = "asac.near"

    def __init__(self, paras: ParasWatcher, nft_viewer: NftViewer):
        self._paras = paras
        self._nft_viewer = nft_viewer

    def _get_market_data(self, i):
        data = self._paras.get_market_data(self.contract_id, str(i))
        if data and "result" in data:
            return data["result"]
        else:
            return None

    def _get_nft_token(self, i):
        data = self._nft_viewer.get_token(self.contract_id, str(i))
        if data and "result" in data:
            return data["result"]
        else:
            return None

    def get_all_token_status(self):
        tokens = {}
        for i in range(3333):
            listing = self._get_market_data(i)
            nft = self._get_nft_token(i)
            tokens[i] = {
                "listing": listing,
                "nft": nft
            }
        return tokens
