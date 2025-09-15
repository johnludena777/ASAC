use near_contract_standards::non_fungible_token::Token;
use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{UnorderedMap, UnorderedSet, Vector, LookupMap};
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::serde_json;
use near_sdk::{
    env, ext_contract, log, near_bindgen, AccountId, Promise, PromiseOrValue, PromiseResult,
};
use std::collections::HashMap;

mod admin;
mod ft_callbacks;
mod nft_callbacks;
mod test;

near_sdk::setup_alloc!();

const DEFAULT_MINIMUM_TICKET_SUPPLY: u32 = 10;
const DEFAULT_MINIMUM_DURATION: u64 = 10_000_000_000;
const DEFAULT_INITIAL_STORAGE_COST: u128 = 4_770_000_035_000_000_000_000;
const DEFAULT_TICKET_STORAGE_COST: u128 = 700_000_000_000_000_000_000;
const DEFAULT_RAFFLE_CREATION_FEE: u128 = 0;

const GAS_NFT_TRANSFER: u128 = 30_000_000_000_000;
const GAS_FT_TRANSFER: u128 = 5_000_000_000_000;
const DEPOSIT_FT_REGISTER: u128 = 1_250_000_000_000_000_000_000;

#[derive(BorshDeserialize, BorshSerialize)]
pub struct Raffle {
    creator_id: AccountId,
    nft_contract_id: AccountId,
    token_id: String,
    end_time: u64,
    ft_contract_id: AccountId,
    price: u128,
    entries: Vector<AccountId>,
    claimed: bool,
    winner_id: Option<AccountId>,
    amount: u128,
    ticket_supply: u64,
    active: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(crate = "near_sdk::serde")]
pub struct RaffleInfo {
    raffe_id: u64,
    nft_contract_id: AccountId,
    token_id: String,
    ft_contract_id: AccountId,
    price: u128,
    end_time: u64,
    num_entries: u64,
    status: String,
    winner_id: Option<AccountId>,
    ticket_supply: u64,
    active: bool,
}

#[ext_contract(ext_nft_contract)]
trait NFTContract {
    fn nft_transfer(&mut self, receiver_id: AccountId, token_id: String);
    fn nft_token(&self, token_id: String) -> Option<Token>;
}

#[ext_contract(ext_token_contract)]
trait FTContract {
    fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128) -> String;
    fn storage_deposit(&mut self, account_id: AccountId, registration_only: bool);
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize)]
pub struct RaffleCreator {
    owner_id: AccountId,
    raffles: Vector<Raffle>,
    raffle_ids_by_creator_id: LookupMap<AccountId, Vector<u64>>,
    raffle_ids_by_buyer_id: LookupMap<AccountId, UnorderedSet<u64>>,
    nft_contract_ids: UnorderedSet<AccountId>,
    royalty_for_accounts: HashMap<AccountId, u16>,
    royalty_rate_per_tokens: UnorderedMap<AccountId, u16>,
    minimum_ticket_supply: u32,
    minimum_duration: u64,
    raffle_creation_fee: u128,
    initial_storage_cost: u128,
    ticket_storage_cost: u128,
}

impl Default for RaffleCreator {
    fn default() -> Self {
        env::panic(format!("The contract is not initialized").as_bytes());
        RaffleCreator {
            owner_id: "".to_string(),
            raffles: Vector::new(b"raffles".to_vec()),
            raffle_ids_by_creator_id: LookupMap::new(b"by_creator_id".to_vec()),
            raffle_ids_by_buyer_id: LookupMap::new(b"by_buyer_id".to_vec()),
            nft_contract_ids: UnorderedSet::new(b"nft_contract_ids".to_vec()),
            royalty_for_accounts: HashMap::new(),
            royalty_rate_per_tokens: UnorderedMap::new(b"royalty_rate_per_tokens".to_vec()),
            minimum_ticket_supply: DEFAULT_MINIMUM_TICKET_SUPPLY,
            minimum_duration: DEFAULT_MINIMUM_DURATION,
            raffle_creation_fee: DEFAULT_RAFFLE_CREATION_FEE,
            initial_storage_cost: DEFAULT_INITIAL_STORAGE_COST,
            ticket_storage_cost: DEFAULT_TICKET_STORAGE_COST,
        }
    }
}

#[near_bindgen]
impl RaffleCreator {
    #[init]
    pub fn new(owner_id: AccountId) -> Self {
        //create a variable of type Self with all the fields initialized.
        let mut this = Self {
            owner_id: owner_id,
            raffles: Vector::new(b"raffles".to_vec()),
            raffle_ids_by_creator_id: LookupMap::new(b"by_creator_id".to_vec()),
            raffle_ids_by_buyer_id: LookupMap::new(b"by_buyer_id".to_vec()),
            nft_contract_ids: UnorderedSet::new(b"nft_contract_ids".to_vec()),
            royalty_for_accounts: HashMap::new(),
            royalty_rate_per_tokens: UnorderedMap::new(b"royalty_rate_per_tokens".to_vec()),
            minimum_ticket_supply: DEFAULT_MINIMUM_TICKET_SUPPLY,
            minimum_duration: DEFAULT_MINIMUM_DURATION,
            raffle_creation_fee: DEFAULT_RAFFLE_CREATION_FEE,
            initial_storage_cost: DEFAULT_INITIAL_STORAGE_COST,
            ticket_storage_cost: DEFAULT_TICKET_STORAGE_COST,
        };

        this
    }

    //Owner Method
    //User Method
    #[payable]
    pub fn create_raffle(
        &mut self,
        nft_contract_id: AccountId,
        token_id: String,
        end_time: u64,
        ft_contract_id: AccountId,
        price: U128,
        ticket_supply: u64,
    ) -> u64 {
        assert!(
            ticket_supply >= self.minimum_ticket_supply.into(),
            "Ticket Supply should be set to at least {}.",
            self.minimum_ticket_supply
        );

        assert!(
            self.nft_contract_ids.contains(&nft_contract_id),
            "nft_contract_id is not allowed!"
        );

        assert!(
            self.royalty_rate_per_tokens.get(&ft_contract_id).is_some(),
            "ft_contract_id is not allowed!"
        );

        assert!(
            env::block_timestamp() +  self.minimum_duration < end_time,
            "end_time does not meet the minimum raffle duration condition!"
        );


        let mut required_deposit = self.raffle_creation_fee + self.initial_storage_cost + u128::from(ticket_supply) * self.ticket_storage_cost;

        assert!(
            required_deposit == env::attached_deposit(),
            "Must deposit exactly {} NEAR.",
            required_deposit
        );

        let raffle_index = self.raffles.len();

        self.raffles.push(
            &(Raffle {
                creator_id: env::predecessor_account_id(),
                nft_contract_id: nft_contract_id,
                token_id,
                end_time: end_time,
                ft_contract_id: ft_contract_id.clone(),
                price: u128::from(price),
                entries: Vector::new(
                    format!("entries_{}", raffle_index)
                        .as_bytes()
                        .to_vec(),
                ),
                claimed: false,
                winner_id: None,
                amount: 0,
                ticket_supply: ticket_supply,
                active: false,
            }),
        );

        let mut user_raffle_ids = self
            .raffle_ids_by_creator_id
            .get(&env::predecessor_account_id())
            .unwrap_or(Vector::new(
                format!("by_creator_id_{}", env::predecessor_account_id())
                    .as_bytes()
                    .to_vec(),
            ));
        user_raffle_ids.push(&raffle_index.clone());
        self.raffle_ids_by_creator_id
            .insert(&env::predecessor_account_id(), &user_raffle_ids);

        raffle_index
    }

    pub fn get_raffle_ids_by_creator_id(&self, account_id: AccountId) -> Vec<u64> {
        let by_creator_id = self.raffle_ids_by_creator_id.get(&account_id);
        if by_creator_id.is_some() {
            by_creator_id.unwrap().to_vec()
        } else {
            vec![]
        }
    }
    
    pub fn get_num_raffles(&self) -> u64 {
        self.raffles.len()
    }

    pub fn has_raffle(&self, account_id: AccountId) -> bool {
        if self.raffle_ids_by_creator_id.get(&account_id).is_none() {
            return false;
        } else {
            return true;
        }
    }

    pub fn get_num_tickets_sold(&self, raffle_index: u64) -> u64 {
        self.raffles.get(raffle_index).unwrap().entries.len()
    }

    pub fn get_nft_contract_id(&self, raffle_index: u64) -> AccountId {
        self.raffles.get(raffle_index).unwrap().nft_contract_id
    }

    pub fn get_token_id(&self, raffle_index: u64) -> String {
        self.raffles.get(raffle_index).unwrap().token_id
    }

    pub fn get_active(&self, raffle_index: u64) -> bool {
        self.raffles.get(raffle_index).unwrap().active
    }

    pub fn get_end_time(&self, raffle_index: u64) -> u64 {
        self.raffles.get(raffle_index).unwrap().end_time
    }

    pub fn get_claimed(&self, raffle_index: u64) -> bool {
        self.raffles.get(raffle_index).unwrap().claimed
    }

    pub fn get_winner_id(&self, raffle_index: u64) -> Option<AccountId> {
        self.raffles.get(raffle_index).unwrap().winner_id
    }

    pub fn get_entries(&self, raffle_index: u64) -> Vec<AccountId> {
        self.raffles.get(raffle_index).unwrap().entries.to_vec()
    }

    pub fn get_raffle(&self, raffle_index: u64) -> RaffleInfo {
        RaffleInfo {
            raffe_id: raffle_index,
            nft_contract_id: self.raffles.get(raffle_index).unwrap().nft_contract_id,
            token_id: self.raffles.get(raffle_index).unwrap().token_id,
            ft_contract_id: self.raffles.get(raffle_index).unwrap().ft_contract_id,
            price: self.raffles.get(raffle_index).unwrap().price,
            end_time: self.raffles.get(raffle_index).unwrap().end_time,
            num_entries: self.raffles.get(raffle_index).unwrap().entries.len(),
            status: if env::block_timestamp() > self.raffles.get(raffle_index).unwrap().end_time {
                match self.raffles.get(raffle_index).unwrap().winner_id {
                    Some(_x) => "claimed".to_string(),
                    None => "ended".to_string(),
                }
            } else {
                if self.raffles.get(raffle_index).unwrap().active {
                    "open".to_string()
                } else {
                    "not started".to_string()
                }
            },
            winner_id: self.raffles.get(raffle_index).unwrap().winner_id,
            ticket_supply: self.raffles.get(raffle_index).unwrap().ticket_supply,
            active: self.raffles.get(raffle_index).unwrap().active,
        }
    }

    pub fn get_raffles(&self, start_index: u64, count: u64) -> Vec<RaffleInfo> {
        let mut result = Vec::new();

        for (i, _item) in self
            .raffles
            .iter()
            .skip(start_index as usize)
            .take(count as usize)
            .enumerate()
        {
            result.push(self.get_raffle(start_index + i as u64));
        }

        result
    }

    pub fn get_buyer_raffle_supply(&self, account_id:AccountId) -> u64 {
        let by_buyer_id = self.raffle_ids_by_buyer_id.get(&account_id);
        let mut raffle_ids;
        if by_buyer_id.is_some() {
            raffle_ids = by_buyer_id.unwrap();
        } else {
            return 0;
        }

        return raffle_ids.len();
    }

    pub fn get_buyer_raffle_ids(&self, account_id:AccountId, start_index: u64, count: u64) -> Vec<u64> {
        let mut result = Vec::new();
        let by_buyer_id = self.raffle_ids_by_buyer_id.get(&account_id);
        let mut raffle_ids;
        let mut raffle_ids_vector;
        if by_buyer_id.is_some() {
            raffle_ids = by_buyer_id.unwrap();
            raffle_ids_vector = raffle_ids.as_vector();
        } else {
            return vec![];
        }

        let mut end_index = start_index + count;
        let length = raffle_ids.len();

        if end_index > length {
            end_index = length;
        }
        
        if end_index > start_index {
            return vec![];
        }
        
        for index in start_index..end_index{
            result.push( raffle_ids_vector.get(index).unwrap() );
        }

        result
    }

    #[payable]
    pub fn enter(&mut self, raffle_index: u64, num: u64) {
        assert!(
            self.raffles.get(raffle_index).is_some(),
            "Raffle does not exist"
        );

        let mut num_to_buy = num;

        if self.raffles.get(raffle_index).unwrap().ticket_supply
            < (self.raffles.get(raffle_index).unwrap().entries.len() + num)
        {
            num_to_buy = self.raffles.get(raffle_index).unwrap().ticket_supply
                - self.raffles.get(raffle_index).unwrap().entries.len();
            assert!(num_to_buy > 0, "Exceed Ticket Supply");
        }

        assert!(
            self.raffles.get(raffle_index).unwrap().ft_contract_id == "near".to_string(),
            "Current Raffle is working with Near"
        );

        if env::attached_deposit()
            < num_to_buy as u128 * self.raffles.get(raffle_index).unwrap().price
        {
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
            raffle.entries.push(&env::predecessor_account_id());
        }

        raffle.amount = raffle.amount.checked_add(num_to_buy as u128 * raffle.price).unwrap();

        self.raffles.replace(raffle_index, &raffle);

        let remaining_amount = env::attached_deposit() - num_to_buy as u128 * raffle.price;

        let by_buyer_id = self.raffle_ids_by_buyer_id.get(&env::predecessor_account_id());
        let mut raffle_ids;
        if by_buyer_id.is_some() {
            raffle_ids = by_buyer_id.unwrap();
        } else {
            raffle_ids = UnorderedSet::new(format!("by_buyer_id_{}", env::predecessor_account_id())
            .as_bytes()
            .to_vec());
        }

        if raffle_ids.contains(&raffle_index) == false {
            raffle_ids.insert(&raffle_index);
        }

        self.raffle_ids_by_buyer_id.insert(&env::predecessor_account_id(), &raffle_ids);

        if remaining_amount > 0 {
            Promise::new(env::predecessor_account_id()).transfer(remaining_amount);
        }
    }

    pub fn resolve(&mut self, raffle_index: u64) {
        let raffle_info_value = self.raffles.get(raffle_index);
        if raffle_info_value.is_none() {
            env::panic(format!("Raffle does not exist").as_bytes());
        }
        let mut raffle_info = raffle_info_value.unwrap();
        assert!(
            &env::predecessor_account_id() == &self.owner_id || &env::predecessor_account_id() == &raffle_info.creator_id,
            "Only the owner or creator is allowed to invoke this method"
        );

        if raffle_info.active == false {
            env::panic(format!("Raffle is not activated yet").as_bytes());
        }

        if env::block_timestamp() < raffle_info.end_time {
            env::panic(format!("Raffle hasn't ended").as_bytes());
        }

        if raffle_info.claimed {
            env::panic(format!("Prize already claimed").as_bytes());
        }

        if raffle_info.entries.len() == 0 {
            // Raffle have no entry and so returning NFT to the Raffle Creator.
            ext_nft_contract::nft_transfer(
                raffle_info.creator_id.clone(),
                raffle_info.token_id.clone(),
                &raffle_info.nft_contract_id,
                1,
                30_000_000_000_000,
            );
            return;
        }

        let ind = ((*env::random_seed().get(0).unwrap() as f64)
            * (raffle_info.entries.len() as f64)
            / (u8::MAX as f64)) as u64;

        let winner_id = raffle_info.entries.get(ind).unwrap();

        ext_nft_contract::nft_transfer(
            winner_id.clone(),
            self.raffles.get(raffle_index).unwrap().token_id.clone(),
            &self.raffles.get(raffle_index).unwrap().nft_contract_id,
            1,
            GAS_NFT_TRANSFER.try_into().unwrap(),
        );

        raffle_info.claimed = true;
        raffle_info.winner_id = Some(winner_id);

        let royalty_amount = raffle_info.amount.checked_mul(self.royalty_rate_per_tokens.get(&raffle_info.ft_contract_id).unwrap() as u128).unwrap().checked_div(10_000).unwrap();

        for recipient_id in self.royalty_for_accounts.keys() {
            let royalty = self.royalty_for_accounts.get(&recipient_id.clone()).unwrap();
            if raffle_info.ft_contract_id == "near".to_string() {
                Promise::new(recipient_id.clone()).transfer(royalty_amount.checked_mul(u128::from(*royalty)).unwrap().checked_div(10_000).unwrap());
            } else {
                ext_token_contract::storage_deposit(
                    recipient_id.clone(),
                    true,
                    &raffle_info.ft_contract_id,
                    DEPOSIT_FT_REGISTER,
                    GAS_FT_TRANSFER.try_into().unwrap(),
                );
                ext_token_contract::ft_transfer(
                    recipient_id.clone(),
                    U128::from(royalty_amount.checked_mul(u128::from(*royalty)).unwrap().checked_div(10_000).unwrap()),
                    &raffle_info.ft_contract_id,
                    1,
                    GAS_FT_TRANSFER.try_into().unwrap(),
                );
            }
        }

        let creator_amount = raffle_info.amount.checked_sub(royalty_amount).unwrap();

        if raffle_info.ft_contract_id == "near".to_string() {
            Promise::new(raffle_info.creator_id.clone()).transfer(creator_amount.checked_add(self.ticket_storage_cost.checked_mul(raffle_info.entries.len().try_into().unwrap()).unwrap()).unwrap());
        } else {
            ext_token_contract::storage_deposit(
                raffle_info.creator_id.clone(),
                true,
                &raffle_info.ft_contract_id,
                DEPOSIT_FT_REGISTER,
                GAS_FT_TRANSFER.try_into().unwrap(),
            );
            ext_token_contract::ft_transfer(
                raffle_info.creator_id.clone(),
                U128::from(creator_amount as u128),
                &raffle_info.ft_contract_id,
                1,
                GAS_FT_TRANSFER.try_into().unwrap(),
            );
            Promise::new(raffle_info.creator_id.clone()).transfer(self.ticket_storage_cost.checked_mul(raffle_info.entries.len().try_into().unwrap()).unwrap());
        }

        raffle_info.entries.clear();

        self.raffles.replace(raffle_index, &raffle_info);
    }
}
