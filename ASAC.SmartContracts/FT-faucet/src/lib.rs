use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::{
    near_bindgen, AccountId, assert_one_yocto, ext_contract, PanicOnDefault, env, Gas
};
use near_sdk::json_types::U128;

const DEPOSIT_FT_REGISTER: u128 = 1_250_000_000_000_000_000_000;

#[ext_contract(ext_token_contract)]
trait FTContract {
    fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128) -> String;
    fn storage_deposit(&mut self, account_id: AccountId, registration_only: bool);
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize, PanicOnDefault)]
pub struct FaucetContract {
    pub owner_id: AccountId,
    pub pay_amount: U128,
    pub ft_contract: AccountId
}

#[near_bindgen]
impl FaucetContract {
    #[init]
    pub fn new(
        owner_id: AccountId,
        pay_amount: U128,
        ft_contract: AccountId
    ) -> Self {
        Self {
            owner_id,
            pay_amount,
            ft_contract
        }
    }

    fn assert_contract_owner(&self) {
        assert_eq!(
            self.owner_id,
            env::signer_account_id(),
            "ASAC: Only owner can execute this function."
        );
    }

    pub fn set_ft_contract(&mut self, ft_contract: AccountId) {
        self.assert_contract_owner();
        self.ft_contract = ft_contract;
    }

    pub fn get_ft_contract(&self) -> AccountId {
        self.ft_contract.clone()
    }

    pub fn set_pay_amount_id(&mut self, pay_amount: U128) {
        self.assert_contract_owner();
        self.pay_amount = pay_amount;
    }

    pub fn get_ft_contract_id(&self) -> U128 {
        U128::from(self.pay_amount)
    }

    pub fn get_ft(&self) {
        assert_one_yocto();

        ext_token_contract::storage_deposit(
            env::signer_account_id().clone(),
            true,
            self.ft_contract.clone(),
            DEPOSIT_FT_REGISTER,
            Gas(5_000_000_000_000)
        );
        ext_token_contract::ft_transfer(
            env::signer_account_id().clone(),
            U128::from(self.pay_amount),
            self.ft_contract.clone(),
            1,
            Gas(5_000_000_000_000)
        );
    }
}