use crate::*;
use near_sdk::PromiseOrValue;

#[derive(Deserialize, Serialize)]
#[serde(crate = "near_sdk::serde")]
pub struct PaymentInfo {
    raffle_index: u64,
    num: u64,
}

trait FungibleTokenReceiver {
    fn ft_on_transfer(
        &mut self,
        sender_id: AccountId,
        amount: U128,
        msg: String,
    ) -> PromiseOrValue<U128>;
}

#[near_bindgen]
impl FungibleTokenReceiver for RaffleCreator {
    fn ft_on_transfer(
        &mut self,
        sender_id: AccountId,
        amount: U128,
        msg: String,
    ) -> PromiseOrValue<U128> {
        let v: PaymentInfo = serde_json::from_str(&msg).unwrap();

        let raffle_index = v.raffle_index;
        let mut num_to_buy = v.num;

        assert!(
            self.raffles.get(raffle_index).is_some(),
            "Raffle does not exist"
        );

        assert!(
            self.raffles.get(raffle_index).unwrap().ft_contract_id != "near".to_string(),
            "Current Raffle requires ft_contract address"
        );

        if self.raffles.get(raffle_index).unwrap().ticket_supply
            < (self.raffles.get(raffle_index).unwrap().entries.len() + num_to_buy)
        {
            num_to_buy = self.raffles.get(raffle_index).unwrap().ticket_supply
                - self.raffles.get(raffle_index).unwrap().entries.len();
            assert!(num_to_buy > 0, "Exceed Ticket Supply");
        }

        assert_eq!(
            env::predecessor_account_id(),
            self.raffles.get(raffle_index).unwrap().ft_contract_id,
            "The FT token is not allowed for this raffle"
        );
        log!(
            "in ft_on_transfer; sender_id={}, amount={:?}, msg={}",
            &sender_id,
            amount,
            msg
        );

        if u128::from(amount) < num_to_buy as u128 * self.raffles.get(raffle_index).unwrap().price {
            env::panic(
                format!(
                    "{} raffle tickets costs {}",
                    num_to_buy,
                    num_to_buy as u128 * self.raffles.get(raffle_index).unwrap().price
                )
                .as_bytes(),
            );
        }

        if self.raffles.get(raffle_index).unwrap().active == false {
            env::panic(format!("Raffle is not activated yet").as_bytes());
        }

        if env::block_timestamp() > self.raffles.get(raffle_index).unwrap().end_time {
            env::panic(format!("Raffle has ended").as_bytes());
        }

        let mut raffle = self.raffles.get(raffle_index).unwrap();
        for _i in 0..num_to_buy {
            raffle.entries.push(&sender_id);
        }

        raffle.amount = raffle.amount.checked_add(num_to_buy as u128 * raffle.price).unwrap();

        let by_buyer_id = self.raffle_ids_by_buyer_id.get(&sender_id);
        let mut raffle_ids;
        if by_buyer_id.is_some() {
            raffle_ids = by_buyer_id.unwrap();
        } else {
            raffle_ids = UnorderedSet::new(format!("by_buyer_id_{}", sender_id)
            .as_bytes()
            .to_vec());
        }

        if raffle_ids.contains(&raffle_index) == false {
            raffle_ids.insert(&raffle_index);
        }

        self.raffle_ids_by_buyer_id.insert(&sender_id, &raffle_ids);

        self.raffles.replace(raffle_index, &raffle);

        PromiseOrValue::Value(U128::from(
            u128::from(amount) - num_to_buy as u128 * self.raffles.get(raffle_index).unwrap().price,
        ))
    }
}
