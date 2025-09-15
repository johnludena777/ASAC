use crate::*;
use near_sdk::json_types::ValidAccountId;
use near_sdk::MockedBlockchain;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use near_sdk::test_utils::{accounts, VMContextBuilder};
    use near_sdk::testing_env;
    use std::collections::HashMap;

    use super::*;

    fn get_context(predecessor_account_id: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder
            .current_account_id(accounts(0))
            .signer_account_id(ValidAccountId::try_from(predecessor_account_id.clone()).unwrap())
            .predecessor_account_id(ValidAccountId::try_from(predecessor_account_id).unwrap());
        builder
    }

    #[test]
    #[should_panic(expected = "The contract is not initialized")]
    fn test_default_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let contract = RaffleCreator::default();
    }

    #[test]
    fn test_new_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let contract = RaffleCreator::new(accounts(1).to_string());
    }

    #[test]
    #[should_panic]
    fn test_assert_owner_when_user_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        let nft_contract_id1 = "test1.testnet".to_string();

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(2))
            .build());

        contract.append_nft_contract_id(nft_contract_id1.clone());
    }

    #[test]
    fn test_nft_contract_id_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let nft_contract_id1 = "test1.testnet".to_string();
        contract.append_nft_contract_id(nft_contract_id1.clone());

        let nft_contract_id2 = "test2.testnet".to_string();
        contract.append_nft_contract_id(nft_contract_id2.clone());

        let mut nft_contract_id_list = contract.get_nft_contract_ids();
        assert_eq!(nft_contract_id_list, vec![nft_contract_id1.clone(), nft_contract_id2.clone()]);

        contract.remove_nft_contract_id(nft_contract_id2.clone());

        nft_contract_id_list = contract.get_nft_contract_ids();
        assert_eq!(nft_contract_id_list, vec![nft_contract_id1.clone()]);
    }

    #[test]
    #[should_panic(expected = "Total royalty should be equal to 10000.")]
    fn test_royalty_for_accounts_when_sum_not_10000_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let mut royalty_for_accounts : HashMap<AccountId, u16> = HashMap::new();
        royalty_for_accounts.insert("test1.testnet".to_string(), 4000);

        contract.set_royalty_for_accounts(royalty_for_accounts.clone());
    }

    #[test]
    fn test_royalty_for_accounts_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let mut royalty_for_accounts : HashMap<AccountId, u16> = HashMap::new();
        royalty_for_accounts.insert("test1.testnet".to_string(), 4000);
        royalty_for_accounts.insert("test2.testnet".to_string(), 6000);
    
        contract.set_royalty_for_accounts(royalty_for_accounts.clone());
    
        let royalties = contract.get_royalty_for_accounts();
    
        assert_eq!(royalty_for_accounts, royalties);
    }

    #[test]
    fn test_raffle_creation_fee_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let raffle_creation_fee : U128 = U128(10_000_000_000);
        contract.set_raffle_creation_fee(raffle_creation_fee);
    
        let creation_fee = contract.get_raffle_creation_fee();
    
        assert_eq!(creation_fee, raffle_creation_fee);
        
    }

    #[test]
    fn test_royalty_rate_per_tokens_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let mut royalty_rate_per_tokens : Vec<(AccountId, u16)> = Vec::new();
        royalty_rate_per_tokens.push(("test1.testnet".to_string(), 2000));
        royalty_rate_per_tokens.push(("test2.testnet".to_string(), 3000));
        royalty_rate_per_tokens.push(("test3.testnet".to_string(), 4000));
    
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4000);
    
        let mut royalty_rates = contract.get_royalty_rate_per_tokens();
        assert_eq!(royalty_rate_per_tokens, royalty_rates);

        royalty_rate_per_tokens.remove(1);
        contract.remove_royalty_rate_per_token("test2.testnet".to_string());
    
        royalty_rates = contract.get_royalty_rate_per_tokens();
        assert_eq!(royalty_rate_per_tokens, royalty_rates);
    }

    #[test]
    fn test_minimum_ticket_supply_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let minimum_ticket_supply: u32 = 100;
        contract.set_minimum_ticket_supply(minimum_ticket_supply);
    
        let supply = contract.get_minimum_ticket_supply();
        assert_eq!(minimum_ticket_supply, supply);
    }

    #[test]
    fn test_minimum_duration_when_admin_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        let minimum_duration: u64 = 100;
        contract.set_minimum_duration(minimum_duration);
    
        let duration = contract.get_minimum_duration();
        assert_eq!(minimum_duration, duration);
    }


    #[test]
    fn test_create_raffle_when_user_expect_succeed() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        let now = env::block_timestamp();
        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), ( now + 3_700_000_000_000), "test2.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);

        assert_eq!(contract.get_raffle_ids_by_creator_id(accounts(2).to_string()), vec![0]);

        assert_eq!(contract.get_num_raffles(), 1);

        assert_eq!(contract.has_raffle(accounts(2).to_string()), true);

        assert_eq!(contract.get_nft_contract_id(0), "test1.testnet".to_string());

        assert_eq!(contract.get_token_id(0), "0".to_string());

        assert_eq!(contract.get_active(0), false);

        assert_eq!(contract.get_end_time(0), now + 3_700_000_000_000);
    }

    #[test]
    #[should_panic(expected = "nft_contract_id is not allowed!")]
    fn test_create_raffle_when_nft_contract_id_incorrect_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test3.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_700_000_000_000), "test2.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);
    }

    #[test]
    #[should_panic(expected = "Ticket Supply should be set to at least 100.")]
    fn test_create_raffle_when_ticket_supply_incorrect_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_700_000_000_000), "test2.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 50);
    }

    #[test]
    #[should_panic(expected = "ft_contract_id is not allowed!")]
    fn test_create_raffle_when_ft_contract_id_incorrect_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_700_000_000_000), "test4.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);
    }

    #[test]
    #[should_panic(expected = "end_time does not meet the minimum raffle duration condition!")]
    fn test_create_raffle_when_end_time_incorrect_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_500_000_000_000), "test2.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);
    }

    #[test]
    #[should_panic(expected ="Must deposit exactly 144870000035000000000000 NEAR.")]
    fn test_create_raffle_when_deposit_incorrect_expect_fail() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());


        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("test3.testnet".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(134_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_700_000_000_000), "test2.testnet".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);
    }

    #[test]
    #[should_panic(expected ="Raffle is not activated yet")]
    fn test_enter_expect_fail_cause_nft_is_not_sent_and_raffle_is_inactive() {
        let mut context = get_context(accounts(1).to_string());
        testing_env!(context.build());
        let mut contract = RaffleCreator::new(accounts(1).to_string());

        testing_env!(context
            .storage_usage(env::storage_usage())
            .predecessor_account_id(accounts(1))
            .build());

        contract.append_nft_contract_id("test1.testnet".to_string());
        contract.append_nft_contract_id("test2.testnet".to_string());
        contract.set_raffle_creation_fee(U128(100_000_000_000_000_000_000));
        contract.insert_royalty_rate_per_token("test1.testnet".to_string(), 2_000);
        contract.insert_royalty_rate_per_token("test2.testnet".to_string(), 3_000);
        contract.insert_royalty_rate_per_token("near".to_string(), 4_000);
        contract.set_minimum_ticket_supply(100);
        contract.set_minimum_duration(3_600_000_000_000);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(144_870_000_035_000_000_000_000)
            .predecessor_account_id(accounts(2))
            .build());

        contract.create_raffle("test1.testnet".to_string(), "0".to_string(), (env::block_timestamp() + 3_700_000_000_000), "near".to_string(), U128(1_000_000_000_000_000_000_000_000), 200);

        testing_env!(context
            .storage_usage(env::storage_usage())
            .attached_deposit(10_000_000_000_000_000_000_000_000)
            .predecessor_account_id(accounts(3))
            .build());

        contract.enter(0, 10);
    }
}
