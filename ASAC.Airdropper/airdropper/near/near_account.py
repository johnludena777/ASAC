from near_api.signer import Signer, KeyPair
from near_api.account import Account, ViewFunctionError
from near_api.providers import JsonProvider, JsonProviderError
from requests import ReadTimeout
from ..config import NearConfig


class ResilientJsonProvider(JsonProvider):
    forced_timeout = 100

    def send_tx_and_wait(self, signed_tx, timeout):
        retry_count = 0
        while True:
            try:
                return super().send_tx_and_wait(signed_tx, timeout)
            except JsonProviderError as e:
                result, *_ = e.args
                if result.get("name") == "HANDLER_ERROR" and result.get("cause", {}).get("name") == "TIMEOUT_ERROR":
                    retry_count += 1
                    if retry_count > 5:
                        raise
            except ReadTimeout:
                retry_count += 1
                if retry_count > 5:
                    raise


def get_near_account(config: NearConfig):
    return Account(
        ResilientJsonProvider(config.provider_url),
        Signer(config.account_id, KeyPair(config.private_key)),
        config.account_id
    )
