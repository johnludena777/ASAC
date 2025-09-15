use near_contract_standards::non_fungible_token::TokenId;
use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LookupMap, UnorderedSet};
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    assert_one_yocto, env, ext_contract, near_bindgen, require, AccountId, Balance,
    BorshStorageKey, CryptoHash, Gas, PanicOnDefault, PromiseOrValue, Timestamp,
};

pub use crate::ft_callbacks::SchoolArgs;
use crate::nft_callbacks::*;
use crate::utils::*;

mod ft_callbacks;
mod nft_callbacks;
mod utils;

#[cfg(test)]
mod test_utils;
#[cfg(test)]
mod tests;

pub type Traits = UnorderedSet<Trait>;
pub type AccountIdTokenId = String;
pub type TokenIds = UnorderedSet<TokenId>;

pub const DEFAULT_GAS: Gas = Gas(20000000000000);
pub const NO_DEPOSIT: u128 = 0;

#[derive(BorshStorageKey, BorshSerialize, BorshDeserialize)]
pub enum StorageKey {
    EnrolledListKey,
    EnrolledTokensByAccountKey,
    EnrolledTokensByAccountInnerKey { account_id_hash: CryptoHash },
    GraduatedListKey,
    GraduatedListInnerKey { token_id_hash: CryptoHash },
}

#[derive(BorshDeserialize, BorshSerialize, Deserialize, Serialize, Debug, PartialEq, Clone)]
#[serde(crate = "near_sdk::serde")]
pub enum Trait {
    Speaking,
    Listening,
    Reading,
    Writing,
}

#[derive(Deserialize, Serialize, PartialEq, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct TraitsJson {
    pub token_id: TokenId,
    pub traits: Vec<Trait>,
}

#[derive(BorshDeserialize, BorshSerialize, PartialEq, Debug, Default)]
pub struct EnrolledData {
    pub owner_id: Option<AccountId>,
    pub tuition_fee: Balance,
    pub start_time: Option<Timestamp>,
    pub unlock_at: Option<Timestamp>,
}

#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
#[serde(crate = "near_sdk::serde")]
pub struct EnrolledDataJson {
    pub token_id: TokenId,
    pub owner_id: Option<AccountId>,
    pub tuition_fee: U128,
    pub start_time: Option<Timestamp>,
    pub unlock_at: Option<Timestamp>,
}

impl EnrolledDataJson {
    pub(crate) fn from(token_id: TokenId, enrolled_data: EnrolledData) -> Self {
        Self {
            token_id: token_id,
            owner_id: enrolled_data.owner_id,
            tuition_fee: U128::from(enrolled_data.tuition_fee),
            start_time: enrolled_data.start_time,
            unlock_at: enrolled_data.unlock_at
        }
    }
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize, PanicOnDefault)]
pub struct SchoolContract {
    /// The owner of the contract.
    pub owner_id: AccountId,

    /// The FT contract that is used for paying tuition.
    pub ft_contract_id: AccountId,

    /// The ASAC NFT contract id.
    pub nft_contract_id: AccountId,

    /// The number of locking days for a training period.
    pub locking_days: u32,

    /// The amount of tuition fee for joining a training to gain a random trait.
    pub tuition_fee: Balance,

    /// The list of tokens that were successfully enrolled.
    pub enrolled_list: LookupMap<TokenId, EnrolledData>,

    /// The list of owner accounts that have tokens are in the training period.
    /// Each account contains the list of tokens that belong to it.
    pub enrolled_tokens_by_account: LookupMap<AccountId, TokenIds>,

    /// The list of tokens that were graduated. Each of them contains its traits.
    pub graduated_list: LookupMap<TokenId, Traits>,
}

#[near_bindgen]
impl SchoolContract {
    #[init]
    pub fn new(
        owner_id: AccountId,
        ft_contract_id: AccountId,
        nft_contract_id: AccountId,
        locking_days: u32,
        tuition_fee: U128,
    ) -> Self {
        Self {
            owner_id,
            ft_contract_id,
            nft_contract_id,
            locking_days,
            tuition_fee: tuition_fee.0,
            enrolled_list: LookupMap::new(StorageKey::EnrolledListKey),
            enrolled_tokens_by_account: LookupMap::new(StorageKey::EnrolledTokensByAccountKey),
            graduated_list: LookupMap::new(StorageKey::GraduatedListKey),
        }
    }

    // Owner

    // owner_id
    pub fn set_owner_id(&mut self, owner_id: AccountId) {
        self.assert_contract_owner();
        self.owner_id = owner_id;
    }

    pub fn get_owner_id(&self) -> AccountId {
        self.owner_id.clone()
    }

    // ft_contract_id
    pub fn set_ft_contract_id(&mut self, ft_contract_id: AccountId) {
        self.assert_contract_owner();
        self.ft_contract_id = ft_contract_id;
    }

    pub fn get_ft_contract_id(&self) -> AccountId {
        self.ft_contract_id.clone()
    }

    // nft_contract_id
    pub fn set_nft_contract_id(&mut self, nft_contract_id: AccountId) {
        self.assert_contract_owner();
        self.nft_contract_id = nft_contract_id;
    }

    pub fn get_nft_contract_id(&self) -> AccountId {
        self.nft_contract_id.clone()
    }

    // locking_days
    pub fn set_locking_days(&mut self, locking_days: u32) {
        self.assert_contract_owner();
        self.locking_days = locking_days;
    }

    pub fn get_locking_days(&self) -> u32 {
        self.locking_days
    }

    // tuition_fee
    pub fn set_tuition_fee(&mut self, tuition_fee: U128) {
        self.assert_contract_owner();
        self.tuition_fee = tuition_fee.0;
    }

    pub fn get_tuition_fee(&self) -> U128 {
        U128::from(self.tuition_fee)
    }

    // Core

    /// Pay the tuition of `amount` for registering the specified `token_id` to training period.
    /// This should be called from 'ft_on_transfer' method.
    /// Return the amount of tuition fee that was used.
    pub(crate) fn internal_pay_tuition(
        &mut self,
        token_id: &TokenId,
        amount: Balance,
    ) -> Balance {
        // Has the token all traits?
        let traits = self.graduated_list.get(&token_id);
        if let Some(traits) = traits {
            assert_eq!(is_full(&traits), false, "ASAC: Token has all traits.");
        }

        // Get enrolled data from list.
        let mut enrolled_data = self
            .enrolled_list
            .get(&token_id)
            .unwrap_or(EnrolledData::default());

        // Is the tuition already paid?
        assert!(enrolled_data.tuition_fee == 0, "ASAC: The tuition is already paid.");

        // Is the tuition fee enough?
        let tuition_fee = self.tuition_fee;
        assert!(amount >= tuition_fee, "ASAC: The amount is less than the tuition fee.");

        // Enroll token to list by modifying the enrolled_list and enrolled_tokens_by_account.
        enrolled_data.tuition_fee = tuition_fee;

        self.enrolled_list.insert(&token_id, &enrolled_data);

        // Return the used tuition fee.
        tuition_fee
    }

    /// Enroll the specified `token_id` that belongs to the specified `account_id` to a traning period.
    /// This should be called from `nft_on_transfer` method.
    /// Return `true` if the process is success, otherwise false.
    pub(crate) fn internal_enroll(&mut self, token_id: &TokenId, account_id: &AccountId) -> bool {

        // Get enrolled data from list.
        let mut enrolled_data = self
            .enrolled_list
            .get(token_id)
            .unwrap_or(EnrolledData::default());

        // Is the tuition already paid? Is the owner the payer?
        assert!(enrolled_data.tuition_fee > 0, "ASAC: No tuition paid.");
        
        // Was token already enrolling?
        assert!(enrolled_data.start_time.is_none(), "ASAC: The token was enrolling.");

        // Insert token_id to the list to track for the owner.
        let mut token_ids = self.get_enrolled_tokens_by_account_or_default(&account_id);
        token_ids.insert(&token_id);
        self.enrolled_tokens_by_account
            .insert(&account_id, &token_ids);

        // Update enrolled data.
        enrolled_data.start_time = Some(env::block_timestamp());
        enrolled_data.unlock_at = Some(enrolled_data.start_time.unwrap() + (self.locking_days as u64)* ONE_DAY_IN_NANO);
        enrolled_data.owner_id = Some(account_id.clone());
        self.enrolled_list.insert(&token_id, &enrolled_data);
    
        true
    }

    /// Withdraw an NFT that was enrolled to a training period.
    /// Require exact one yocto deposit for security purpose.
    /// The owner of the token can withdraw their ASAC. It must specify which token is being withdrawn.
    /// The token is transferred back to the owner. The ASAC is removed from enrolled ASACs.
    /// If a token that is not enrolled, or the request is not the owner, or the training period is complete,
    /// the withdrawal transaction would be rejected.
    #[payable]
    pub fn withdraw(&mut self, token_id: TokenId) {
        let signer = env::signer_account_id();

        assert_one_yocto();

        self.assert_enrolled_token(&signer, &token_id);

        self.internal_remove_enrolled_token(&signer, &token_id);

        ext_nft_contract::nft_transfer(
            signer,
            token_id,
            self.nft_contract_id.clone(),
            DEPOSIT_ONE_YOCTOR,
            TRANSFER_GAS,
        );
    }


    /// Graduate an NFT after its training period is complete.
    /// Require exact one yocto deposit for security purpose.
    /// If the ASAC has spent the learning period on the contract,
    /// it can graduate, where it gains a new random trait from the list of traits it doesn't already have.
    /// The ASAC is returned to its owner.
    /// If graduate is called before the time limit, or on an ASAC that is not enrolled,
    /// or by not the owner of the ASAC, it is rejected.
    #[payable]
    pub fn graduate(&mut self, token_id: TokenId) {
        let signer = env::signer_account_id();
        
        assert_one_yocto();

        self.assert_enrolled_token(&signer, &token_id);

        assert!(
            self.is_training_completed(&token_id),
            "ASAC: The token is in the training period."
        );

        let mut traits = self.get_graduated_traits_or_default(&token_id);

        let random_trait = get_random_trait(&traits);
            
        traits.insert(&random_trait);
        self.graduated_list.insert(&token_id, &traits);
        self.internal_remove_enrolled_token(&signer, &token_id);
        
        ext_nft_contract::nft_transfer(
            signer,
            token_id,
            self.nft_contract_id.clone(),
            DEPOSIT_ONE_YOCTOR,
            TRANSFER_GAS,
        );
    }

    pub(crate) fn internal_remove_enrolled_token(&mut self, account_id: &AccountId, token_id: &TokenId) {
        // Remove token_id from enrolled_list
        self.enrolled_list.remove(&token_id);

        let mut token_ids = self.enrolled_tokens_by_account.get(&account_id).unwrap();
        token_ids.remove(&token_id);

        // If token_ids is empty, remove it from enrolled_tokens_by_account
        if token_ids.is_empty() {
            self.enrolled_tokens_by_account.remove(&account_id);
        } else {
            self.enrolled_tokens_by_account
                .insert(&account_id, &token_ids);
        }
    }

    // Views

    /// Display all traits belong to the specified `token_id`.
    /// Returns a traits object with a list of social traits that token has.
    pub fn nft_traits(&self, token_id: TokenId) -> Option<TraitsJson> {
        let traits = self.graduated_list.get(&token_id);
        if let Some(traits) = traits {
            let vec_traits = traits.as_vector().to_vec();
            Some(TraitsJson {
                token_id: token_id,
                traits: vec_traits,
            })
        } else {
            None
        }
    }

    /// List of enrolled ASACs on the contract for a given `account_id`.
    /// Supports pagination. Should specify time until graduation.
    pub fn nft_enrolled_for_owner(
        &self,
        account_id: AccountId,
        from_index: u32,
        limit: u32,
    ) -> Vec<EnrolledDataJson> {
        let token_ids = self.enrolled_tokens_by_account.get(&account_id);
        if let Some(token_ids) = token_ids {
            token_ids
                .as_vector()
                .iter()
                .skip(from_index as usize)
                .take(limit as usize)
                .map(|token_id| {
                    let enrolled_data = self.enrolled_list.get(&token_id).unwrap();
                    EnrolledDataJson::from(token_id, enrolled_data)
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn nft_enrolled_supply_for_owner(&self, account_id: AccountId) -> u64 {
        let token_ids = self.enrolled_tokens_by_account.get(&account_id);
        if let Some(token_ids) = token_ids {
            // When an account own an token in enrolled_tokens_by_account, this token for sure is enrolled. So no need to make things complicated.
            token_ids.len()
        } else {
            0
        }
    }

    /// Return if tuition has been paid for a token.
    pub fn nft_tuition_paid(&self, token_id: TokenId) -> Option<EnrolledDataJson> {
        let enrolled_data = self.enrolled_list.get(&token_id);
        if let Some(enrolled_data) = enrolled_data {
            Some(EnrolledDataJson::from(token_id, enrolled_data))
        } else {
            None
        }
    }
}