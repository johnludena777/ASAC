use crate::*;

#[derive(Deserialize, Serialize)]
#[serde(crate = "near_sdk::serde")]
pub struct SchoolArgs {
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_id: Option<TokenId>,
}

#[near_bindgen]
#[allow(unused_variables)]
impl SchoolContract {
    /// Returns the positive `U128' if token should be returned to `sender_id`
    /// One supported `msg`:
    /// * `"{"action":"pay_tuition", "token_id": "TOKEN_ID"}"` - Pay tuition for an NFT to join the training course.
    /// * If success then return the unused amount of token.
    /// Otherwise panics, which should also return token to `sender_id`.
    pub fn ft_on_transfer(
        &mut self,
        sender_id: AccountId,
        amount: U128,
        msg: String,
    ) -> PromiseOrValue<U128> {
        let predecessor_account_id = env::predecessor_account_id();

        // Verifying that we were called by fungible token contract that we expect.
        // All other tokens except for $ASAC is rejected.
        require!(
            predecessor_account_id == self.ft_contract_id,
            format!(
                "ASAC: Only supports the {} fungible token contract",
                self.ft_contract_id
            )
        );

        let SchoolArgs { action, token_id } =
            near_sdk::serde_json::from_str(&msg).expect("ASAC: Invalid SchoolArgs");

        if action == "pay_tuition" {
            if let Some(token_id) = token_id {
                // Let pay tuition fee and return the used amount.
                let used_balance = self.internal_pay_tuition(&token_id, amount.0);

                // Any excess amount over the tuition fee is refunded.
                return PromiseOrValue::Value(U128(amount.0 - used_balance));
            }
        }

        PromiseOrValue::Value(amount)
    }
}
