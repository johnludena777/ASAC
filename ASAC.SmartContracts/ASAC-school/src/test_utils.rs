use near_sdk::{
    testing_env, AccountId, Balance, Gas, 
    PublicKey, Timestamp, VMContext,
};
use std::str::FromStr;

use crate::*;

pub const LOCKING_DAYS: u32 = 30;
pub const TUITION_FEE: Balance = 100_000_000_000;

pub fn alice() -> AccountId {
    AccountId::new_unchecked("alice".to_string())
}
pub fn bob() -> AccountId {
    AccountId::new_unchecked("bob".to_string())
}

pub fn owner() -> AccountId {
    AccountId::new_unchecked("owner".to_string())
}

pub fn school_contract_id() -> AccountId {
    AccountId::new_unchecked("school_contract".to_string())
}

pub fn ft_contract_id() -> AccountId {
    AccountId::new_unchecked("ft_contract".to_string())
}

pub fn nft_contract_id() -> AccountId {
    AccountId::new_unchecked("nft_contract".to_string())
}

pub struct VMContextBuilder {
    context: VMContext,
}

impl VMContextBuilder {
    pub fn new() -> Self {
        Self {
            context: VMContext {
                current_account_id: school_contract_id(),
                signer_account_id: school_contract_id(),
                signer_account_pk: PublicKey::from_str(
                    "ed25519:6E8sCci9badyRkXb3JoRpBj5p8C6Tw41ELDZoiihKEtp",
                )
                .unwrap(),
                predecessor_account_id: school_contract_id(),
                input: vec![],
                epoch_height: 0,
                block_index: 0,
                // Current time: 29/4/2022 - 9h33'
                block_timestamp: 1651199572000000000,
                account_balance: 0,
                account_locked_balance: 0,
                storage_usage: 10u64.pow(6),
                attached_deposit: 0,
                prepaid_gas: Gas(10u64.pow(18)),
                random_seed: [4; 32],
                view_config: None,
                output_data_receivers: vec![],
            },
        }
    }

    pub fn current_account_id(mut self, account_id: &AccountId) -> Self {
        self.context.current_account_id = account_id.clone();
        self
    }

    pub fn signer_account_id(mut self, account_id: &AccountId) -> Self {
        self.context.signer_account_id = account_id.clone();
        self
    }

    pub fn predecessor_account_id(mut self, account_id: &AccountId) -> Self {
        self.context.predecessor_account_id = account_id.clone();
        self
    }

    pub fn attached_deposit(mut self, amount: Balance) -> Self {
        self.context.attached_deposit = amount;
        self
    }

    pub fn finish(self) -> VMContext {
        self.context
    }
}

pub struct Emulator {
    pub contract: SchoolContract,
    pub context: VMContext,
}

impl Emulator {
    pub fn new(owner: AccountId) -> Self {
        let context = VMContextBuilder::new().current_account_id(&owner).finish();

        testing_env!(context.clone());

        let contract = SchoolContract::new(
            owner.clone(),
            ft_contract_id(),
            nft_contract_id(),
            LOCKING_DAYS,
            U128(TUITION_FEE),
        );

        Emulator { contract, context }
    }

    pub fn default() -> Self {
        Emulator::new(owner().clone())
    }

    pub fn update_context(
        &mut self,
        predecessor_account_id: AccountId,
        signer_account_id: AccountId,
        deposit: Balance,
    ) {
        self.context = VMContextBuilder::new()
            .current_account_id(&school_contract_id())
            .predecessor_account_id(&predecessor_account_id)
            .signer_account_id(&signer_account_id)
            .attached_deposit(deposit)
            .finish();
        testing_env!(self.context.clone());
    }

    pub fn set_block_timestamp(&mut self, timestamp: Timestamp) {
        self.context.block_timestamp = timestamp;

        println!("block_timestamp: {}", timestamp);

        testing_env!(self.context.clone());
    }
}
