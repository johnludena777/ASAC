from typing import Optional
from near_api.account import Account, ViewFunctionError
from requests import ReadTimeout
from .helper import retriable


class Ft:
    max_batch_size = 50
    storage_deposit_amount = 1250000000000000000000
    max_gas = 300000000000000

    def __init__(self, contract_id: str, account: Account):
        self._contract_id = contract_id
        self._account = account

    @retriable(exceptions=(ReadTimeout,))
    def get_balance_of(self, account_id) -> int:
        try:
            return self._account.view_function(
                self._contract_id,
                "ft_balance_of",
                {"account_id": account_id}
            )
        except ViewFunctionError:
            return None

    @retriable(exceptions=(ReadTimeout,))
    def get_balance_of_self(self) -> int:
        try:
            return self._account.view_function(
                self._contract_id,
                "ft_balance_of",
                {"account_id": self._account.account_id}
            )
        except ViewFunctionError:
            return None

    @retriable(exceptions=(ReadTimeout,))
    def get_metadata(self):
        try:
            return self._account.view_function(
                self._contract_id,
                "ft_metadata",
                {}
            )
        except ViewFunctionError:
            return None

    @retriable(exceptions=(ReadTimeout,))
    def get_decimals(self) -> int:
        return self.get_metadata()["result"]["decimals"]

    def ft_transfer_batch(self, transfers: list[tuple[str, int, Optional[str]]]):
        """
        Can batch up to about 80. Must attach maximum gas.
        Example:
        near call dev-1650910319245-68634052487944 ft_transfer_batch
            '{"recipiants": [["tituszban.testnet", "1000000000000000000000000", null], ...]}'
            --accountId aslabs.testnet
            --depositYocto 1
            --gas 300000000000000
        """
        try:
            return self._account.function_call(
                self._contract_id,
                "ft_transfer_batch",
                {"recipients": [(account_id, str(amount), message)
                                for account_id, amount, message in transfers]},
                amount=1,
                gas=self.max_gas
            )
        except ReadTimeout:
            # TODO: Big warning
            pass

    @retriable(exceptions=(ReadTimeout,))
    def storage_balance_of(self, account_id):
        try:
            return self._account.view_function(
                self._contract_id,
                "storage_balance_of",
                {
                    "account_id": account_id
                }
            )["result"]
        except ViewFunctionError:
            return None

    @retriable(exceptions=(ReadTimeout,))
    def storage_balance_bounds(self):
        try:
            return self._account.view_function(
                self._contract_id,
                "storage_balance_bounds",
                {}
            )["result"]
        except ViewFunctionError:
            return None

    def storage_deposit(self, account_id):
        """
        near call dev-1650910319245-68634052487944 storage_deposit 
            '{"account_id": "user2.experiments.aslabs.testnet", "registration_only": true}'
            --accountId aslabs.testnet
            --amount 0.00125
        """
        return self._account.function_call(
            self._contract_id,
            "storage_deposit",
            {"account_id": account_id, "registration_only": True},
            amount=self.storage_deposit_amount
        )
