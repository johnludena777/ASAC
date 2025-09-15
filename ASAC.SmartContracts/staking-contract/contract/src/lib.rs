use near_contract_standards::non_fungible_token::{TokenId};
use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{Vector, LookupMap, UnorderedMap};
use near_sdk::{
    env, log, near_bindgen, ext_contract, PromiseOrValue, AccountId, Gas,
};
use near_sdk::json_types::U128;

#[derive(BorshSerialize, BorshDeserialize)]
pub struct StakeRecords {
    token_ids: Vector<String>,
    timestamps: LookupMap<String, u64>,
}

#[derive(BorshDeserialize, BorshSerialize)]
pub struct StakeContract {
    nft_contract: AccountId,
    token_contract: AccountId,
    reward_per_day: u128,
    total_staked: u64,
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize)]
pub struct StakeFarm {
    staking_contracts: UnorderedMap<String, StakeContract>,
    staking_records: LookupMap<String, StakeRecords>,
}

impl Default for StakeFarm {
    fn default() -> Self {
        Self {
            staking_contracts: UnorderedMap::new(b"staking_contracts".to_vec()),
            staking_records: LookupMap::new(b"staking_records".to_vec()),
        }
    }
}

#[ext_contract(ext_token_contract)]
trait LizzyContract {
    fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128) -> String;
    fn storage_deposit(&mut self, account_id: AccountId);
}

#[ext_contract(ext_nft_contract)]
trait NFTContract {
    fn nft_transfer(&mut self, receiver_id: AccountId, token_id: String);
    fn nft_transfer_call(&mut self, receiver_id: AccountId, token_id: String, approval_id: Option<u64>, memo: Option<String>, msg: String);
}

#[near_bindgen]
impl StakeFarm {

    pub fn add_contract(&mut self, nft_contract: AccountId, token_contract: AccountId, reward_per_day: u128) {
        assert_eq!(
            self.is_contract_registered(nft_contract.clone()),
            false,
            "Contract is already registered"
        );

        assert_eq!("team", env::predecessor_account_id().to_string(), "You can't add contract.");

        self.staking_contracts.insert(&nft_contract.to_string(), &StakeContract{
            nft_contract,
            token_contract,
            reward_per_day,
            total_staked: 0,
        });

    }

    pub fn is_contract_registered(&self, nft_contract: AccountId) -> bool {
        let mut result = false;
        for contract in self.staking_contracts.keys() {
            result = result || contract == nft_contract.to_string();
        }
        result
    }

    pub fn get_staking_record_id(&self, nft_contract: AccountId, sender_id: AccountId) -> String {
        format!("{}|{}", nft_contract, sender_id)
    }

    pub fn nft_on_transfer(&mut self, sender_id: AccountId, previous_owner_id: AccountId, token_id: TokenId, msg: String) -> PromiseOrValue<bool> {
        assert_eq!(
            self.is_contract_registered(env::predecessor_account_id()),
            true,
            "Contract is not supported"
        );
        log!(
            "in nft_on_transfer; sender_id={}, previous_owner_id={}, token_id={}, msg={}",
            &sender_id,
            &previous_owner_id,
            &token_id,
            msg
        );

        let staking_record_id = self.get_staking_record_id(env::predecessor_account_id(), sender_id);

        let record = match self.staking_records.remove(&staking_record_id) {
            Some(mut record) => {
                record.token_ids.push(&token_id.to_string());
                record.timestamps.insert(&token_id, &env::block_timestamp());
                record
            },
            None => {
                let mut result = StakeRecords{
                    token_ids: Vector::new(format!("token_ids_{}", env::predecessor_account_id()).as_bytes().to_vec()),
                    timestamps: LookupMap::new(format!("timestamps_{}", env::predecessor_account_id()).as_bytes().to_vec()),
                };
                result.token_ids.push(&token_id.to_string());
                result.timestamps.insert(&token_id, &env::block_timestamp());
                result
            },
        };

        let mut contract = self.staking_contracts.remove(&env::predecessor_account_id().to_string()).unwrap();

        contract.total_staked += 1;

        self.staking_records.insert(&staking_record_id, &record);
        self.staking_contracts.insert(&env::predecessor_account_id().to_string(), &contract);

        PromiseOrValue::Value(false)

    }

    pub fn get_estimated_reward(&self, nft_contract: AccountId, account_id: AccountId) -> u128 {

        let staking_record_id = self.get_staking_record_id(nft_contract.clone(), account_id);

        if !self.staking_records.contains_key(&staking_record_id) {
            return 0
        }

        let vec = self.staking_records.get(&staking_record_id).unwrap();

        let mut elapsed_time = 0;

        for iter in vec.token_ids.iter() {
            if !vec.timestamps.contains_key(&iter) {
                env::panic_str("You didn't stake this NFTs");
            }
            elapsed_time = elapsed_time + (env::block_timestamp() - vec.timestamps.get(&iter).unwrap());
        }

        log!(
            "Time Elapsed : {}",
            &elapsed_time
        );

        let amount = self.staking_contracts.get(&nft_contract.to_string()).unwrap().reward_per_day * (elapsed_time as u128) / 86400000000000;
        amount as u128
    }

    pub fn get_total_staked(&self, nft_contract: AccountId) -> u64 {
        self.staking_contracts.get(&nft_contract.to_string()).unwrap().total_staked
    }

    pub fn get_staked(&self, nft_contract: AccountId, account_id: AccountId) -> Vec<String> {

        let staking_record_id = self.get_staking_record_id(nft_contract.clone(), account_id);

        if !self.staking_records.contains_key(&staking_record_id) {
            return vec![]
        }

        self.staking_records.get(&staking_record_id).unwrap().token_ids.to_vec()
    }

    pub fn claim(&mut self, nft_contract: AccountId) {

        let staking_record_id = self.get_staking_record_id(nft_contract.clone(), env::predecessor_account_id());

        if !self.staking_records.contains_key(&staking_record_id) {
            env::panic_str("You're not registered");
        }

        let mut vec = self.staking_records.remove(&staking_record_id).unwrap();

        let mut elapsed_time = 0;

        for iter in vec.token_ids.iter() {
            if !vec.timestamps.contains_key(&iter) {
                env::panic_str("You didn't stake this NFTs");
            }
            elapsed_time = elapsed_time + (env::block_timestamp() - vec.timestamps.remove(&iter).unwrap());
            vec.timestamps.insert(&iter, &env::block_timestamp());
        }

        let amount = self.staking_contracts.get(&nft_contract.to_string()).unwrap().reward_per_day * (elapsed_time as u128) / 86400000000000;

        ext_token_contract::storage_deposit(env::predecessor_account_id(), self.staking_contracts.get(&nft_contract.to_string()).unwrap().token_contract.clone(), 1_250_000_000_000_000_000_000, Gas(5_000_000_000_000));
        ext_token_contract::ft_transfer(env::predecessor_account_id(), U128::from(amount as u128), self.staking_contracts.get(&nft_contract.to_string()).unwrap().token_contract, 1, Gas(5_000_000_000_000));
        
        self.staking_records.insert(&format!("{}|{}", nft_contract, env::predecessor_account_id()), &vec);
    }

    pub fn unstake(&mut self, nft_contract: AccountId, token_id: TokenId) -> bool {

        let staking_record_id = self.get_staking_record_id(nft_contract.clone(), env::predecessor_account_id());

        if !self.staking_records.contains_key(&staking_record_id) {
            env::panic_str("You didn't stake any NFTs");
        }

        let mut vec = self.staking_records.remove(&staking_record_id).unwrap();
        
        let mut index = 0;
        for iter in vec.token_ids.iter() {
            if iter == token_id {
                break;
            }
            index = index + 1;
        }

        vec.token_ids.swap_remove(index);

        let timestamp = vec.timestamps.remove(&token_id).unwrap();

        self.staking_records.insert(&staking_record_id, &vec);

        let elapsed_time = (env::block_timestamp() - timestamp) as u128;
        let amount = self.staking_contracts.get(&nft_contract.to_string()).unwrap().reward_per_day * elapsed_time * 31 / 2628000000000000;

        ext_nft_contract::nft_transfer(env::predecessor_account_id(), token_id, self.staking_contracts.get(&nft_contract.to_string()).unwrap().nft_contract, 1, Gas(30_000_000_000_000));

        ext_token_contract::storage_deposit(env::predecessor_account_id(), self.staking_contracts.get(&nft_contract.to_string()).unwrap().token_contract, 1_250_000_000_000_000_000_000, Gas(5_000_000_000_000));
        ext_token_contract::ft_transfer(env::predecessor_account_id(), U128::from(amount as u128), self.staking_contracts.get(&nft_contract.to_string()).unwrap().token_contract, 1, Gas(5_000_000_000_000));

        let mut contract = self.staking_contracts.remove(&nft_contract.to_string()).unwrap();
        contract.total_staked -= 1;

        self.staking_contracts.insert(&nft_contract.to_string(), &contract);

        true
    }
}

// use the attribute below for unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::testing_env;
    use near_sdk::test_utils::VMContextBuilder;

    // simple helper function to take a string literal and return a AccountId
    fn to_valid_account(account: &str) -> AccountId {
        AccountId::try_from(account.to_string()).expect("Invalid account")
    }

    // part of writing unit tests is setting up a mock context
    // provide a `predecessor` here, it'll modify the default context
    fn get_context(predecessor: AccountId, attached_deposit: u128, block_timestamp: u64) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder.predecessor_account_id(predecessor);
        builder.attached_deposit(attached_deposit);
        builder.block_timestamp(block_timestamp);
        builder
    }

    #[test]
    fn add_contract() {
        let context = get_context(to_valid_account("woothugg.near"), 0, 0);
        testing_env!(context.build());

        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);

        assert_eq!(true, contract.is_contract_registered("nft_contract.near".parse().unwrap()));
        assert_eq!(false, contract.is_contract_registered("nft_contract1.near".parse().unwrap()));
        assert_eq!(1, contract.staking_contracts.len());
        assert_eq!("nft_contract.near".parse::<AccountId>().unwrap(), contract.staking_contracts.get(&"nft_contract.near".parse().unwrap()).unwrap().nft_contract);
        assert_eq!("token_contract.near".parse::<AccountId>().unwrap(), contract.staking_contracts.get(&"nft_contract.near".parse().unwrap()).unwrap().token_contract);
        assert_eq!(10000000000000, contract.staking_contracts.get(&"nft_contract.near".to_string()).unwrap().reward_per_day);
    }

    #[test]
    #[should_panic(
        expected = r#"Contract is already reistered"#
    )]
    fn add_contract_second_time() {
        let context = get_context(to_valid_account("woothugg.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
    }

    #[test]
    #[should_panic(
        expected = r#"You can't add contract."#
    )]
    fn add_contract_not_admin() {
        let context = get_context(to_valid_account("foo.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
    }

    #[test]
    #[should_panic(
        expected = r#"Contract is not supported"#
    )]
    fn nft_on_transfer_unsupported_contract() {
        let context = get_context(to_valid_account("foo.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.nft_on_transfer("nft_contract.near".parse().unwrap(), "foo.near".parse().unwrap(), "10".to_string(), "".to_string());
    }

    #[test]
    fn nft_on_transfer() {
        let context = get_context(to_valid_account("nft_contract.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.nft_on_transfer("alice.near".parse().unwrap(), "foo.near".parse().unwrap(), "10".to_string(), "".to_string());

        let record = contract.staking_records.get(&format!("{}|{}", "nft_contract.near", "alice.near")).unwrap();
        let contrac = contract.staking_contracts.get(&"nft_contract.near".to_string()).unwrap();

        assert_eq!("nft_contract.near".parse::<AccountId>().unwrap(), contrac.nft_contract);
        assert_eq!("token_contract.near".parse::<AccountId>().unwrap(), contrac.token_contract);
        assert_eq!(10000000000000, contrac.reward_per_day);
        assert_eq!("10".to_string(), record.token_ids.get(0).unwrap());
        assert_eq!(0, record.timestamps.get(&"10".to_string()).unwrap());
    }

    #[test]
    fn get_estimated_reward() {
        let context = get_context(to_valid_account("nft_contract.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.nft_on_transfer("alice.near".parse().unwrap(), "foo.near".parse().unwrap(), "10".to_string(), "".to_string());

        let context1 = get_context(to_valid_account("nft_contract.near"), 0, 100000000000000000);
        testing_env!(context1.build());

        let reward = contract.get_estimated_reward("nft_contract.near".parse().unwrap(), "alice.near".parse().unwrap());

        assert_eq!(reward, contract.staking_contracts.get(&"nft_contract.near".to_string()).unwrap().reward_per_day * 100000000000000000 / 86400000000000);
    }

    #[test]
    fn get_total_staked() {
        let context = get_context(to_valid_account("nft_contract.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.nft_on_transfer("alice.near".parse().unwrap(), "foo.near".parse().unwrap(), "10".to_string(), "".to_string());

        assert_eq!(1, contract.get_total_staked("nft_contract.near".parse().unwrap()));
    }

    #[test]
    fn get_staked() {
        let context = get_context(to_valid_account("nft_contract.near"), 0, 0);
        testing_env!(context.build());
        
        let mut contract = StakeFarm::default();
        contract.add_contract("nft_contract.near".parse().unwrap(), "token_contract.near".parse().unwrap(), 10000000000000);
        contract.nft_on_transfer("alice.near".parse().unwrap(), "foo.near".parse().unwrap(), "10".to_string(), "".to_string());

        assert_eq!(vec!["10".to_string()], contract.get_staked("nft_contract.near".parse().unwrap(), "alice.near".parse().unwrap()));
    }
}