use crate::*;

#[near_bindgen]
impl RaffleCreator {
    pub(crate) fn assert_owner(&self) {
        assert_eq!(
            &env::predecessor_account_id(),
            &self.owner_id,
            "Only the owner is allowed to invoke this method"
        );
    }

    #[payable]
    pub fn append_nft_contract_id(&mut self, nft_contract_id: AccountId) {
        self.assert_owner();
        self.nft_contract_ids.insert(&nft_contract_id);
    }

    #[payable]
    pub fn remove_nft_contract_id(&mut self, nft_contract_id: AccountId) {
        self.assert_owner();
        self.nft_contract_ids.remove(&nft_contract_id);
    }

    pub fn get_nft_contract_ids(&self) -> Vec<AccountId> {
        self.nft_contract_ids.to_vec()
    }

    #[payable]
    pub fn set_raffle_creation_fee(&mut self, raffle_creation_fee: U128) {
        self.assert_owner();
        self.raffle_creation_fee = u128::from(raffle_creation_fee);
    }

    pub fn get_raffle_creation_fee(&self) -> U128 {
        U128::from(self.raffle_creation_fee)
    }

    #[payable]
    pub fn set_royalty_for_accounts(&mut self, royalty_data: HashMap<AccountId, u16>) {
        self.assert_owner();
        let mut total_royalty = 0;
        for value in royalty_data.values() {
            total_royalty = total_royalty + value;
        }
        assert!(total_royalty == 10_000, "Total royalty should be equal to 10000.");
        self.royalty_for_accounts = royalty_data;
    }

    pub fn get_royalty_for_accounts(&self) -> HashMap<AccountId, u16> {
        self.royalty_for_accounts.clone()
    }

    #[payable]
    pub fn insert_royalty_rate_per_token(&mut self, account_id: AccountId, royalty: u16) {
        self.assert_owner();
        self.royalty_rate_per_tokens.insert(&account_id, &royalty);
    }

    #[payable]
    pub fn remove_royalty_rate_per_token(&mut self, account_id: AccountId) {
        self.assert_owner();
        if self.royalty_rate_per_tokens.remove(&account_id) == None {
            env::panic(format!("Data does not exist").as_bytes());
        }
    }

    pub fn get_royalty_rate_per_tokens(&self) -> Vec<(AccountId, u16)> {
        self.royalty_rate_per_tokens.to_vec()
    }

    #[payable]
    pub fn set_minimum_ticket_supply(&mut self, supply: u32) {
        self.assert_owner();
        self.minimum_ticket_supply = supply;
    }

    pub fn get_minimum_ticket_supply(&self) -> u32 {
        self.minimum_ticket_supply
    }

    #[payable]
    pub fn set_minimum_duration(&mut self, duration: u64) {
        self.assert_owner();
        self.minimum_duration = duration;
    }

    pub fn get_minimum_duration(&self) -> u64 {
        self.minimum_duration
    }

    pub fn get_initial_storage_cost(&self) -> U128 {
        U128::from(self.initial_storage_cost)
    }

    pub fn get_ticket_storage_cost(&self) -> U128 {
        U128::from(self.ticket_storage_cost)
    }

}
