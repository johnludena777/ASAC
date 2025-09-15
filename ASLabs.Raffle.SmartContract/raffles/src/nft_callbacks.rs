use crate::*;

#[derive(Deserialize, Serialize)]
#[serde(crate = "near_sdk::serde")]
pub struct NFTTransferInfo {
    raffle_index: u64,
}

trait NonFungibleTokenReceiver {
    fn nft_on_transfer(
        &mut self,
        sender_id: AccountId,
        previous_owner_id: AccountId,
        token_id: String,
        msg: String,
    ) -> bool;
}

#[near_bindgen]
impl NonFungibleTokenReceiver for RaffleCreator {
    fn nft_on_transfer(
        &mut self,
        sender_id: AccountId,
        previous_owner_id: AccountId,
        token_id: String,
        msg: String,
    ) -> bool {
        let NFTTransferInfo { raffle_index } = serde_json::from_str(&msg).expect("Invalid Raffle Index");
        
        let raffle_info_value = self.raffles.get(raffle_index);
        let mut raffle_info;

        if raffle_info_value.is_none() {
            return true;
        } else {
            raffle_info = raffle_info_value.unwrap();
            if raffle_info.token_id == token_id && raffle_info.nft_contract_id == env::predecessor_account_id() {
                raffle_info.active = true;
            } else {
                return true;
            }
        }

        self.raffles.replace(raffle_index, &raffle_info);
        false
    }
}
