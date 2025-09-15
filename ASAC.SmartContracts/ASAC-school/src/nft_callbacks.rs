use crate::*;
use near_sdk::Gas;

pub const TRANSFER_GAS: Gas = Gas(10_000_000_000_000);
pub const DEPOSIT_ONE_YOCTOR: Balance = 1;

#[ext_contract(ext_nft_contract)]
pub trait NFTContract {
    fn nft_transfer(&mut self, receiver_id: AccountId, token_id: String);
    fn nft_transfer_call(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
        msg: String,
    ) -> PromiseOrValue<bool>;
    fn nft_token(&self, token_id: TokenId) -> Token;
}

#[near_bindgen]
impl SchoolContract {
    /// Returns `true` if token should be returned to `sender_id`
    /// One supported `msg`:
    /// * "enroll" - Enroll an NFT to the training course. If success then return `false`.
    /// Otherwise panics, which should also return token to `sender_id`.
    pub fn nft_on_transfer(
        &mut self,
        sender_id: AccountId,
        previous_owner_id: AccountId,
        token_id: TokenId,
        msg: String,
    ) -> PromiseOrValue<bool> {
        let predecessor_account_id = env::predecessor_account_id();

        // Verifying that we were called by non-fungible token contract that we expect.
        // It should reject any other NFTs.
        require!(
            predecessor_account_id == self.nft_contract_id,
            format!(
                "ASAC: Only supports the {} non-fungible token contract",
                self.nft_contract_id
            )
        );
        env::log_str(
            format!("in nft_on_transfer; sender_id={}, previous_owner_id={}, token_id={}, msg={}",
            &sender_id,
            &previous_owner_id,
            &token_id,
            msg).as_str()
        );
        match msg.as_str() {
            "enroll" => {
                // Enroll an ASAC NFT, if success return true.
                let result = self.internal_enroll(&token_id, &sender_id);

                // Return `true` if token should be returned to `sender_id`.
                // Keep it belongs to the school if enrolled successfully.
                PromiseOrValue::Value(!result)
            }
            _ => env::panic_str("ASAC: Unsupported msg"),
        }
    }
}
