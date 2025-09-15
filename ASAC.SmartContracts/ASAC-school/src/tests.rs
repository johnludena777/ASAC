use crate::*;

use crate::test_utils::*;

#[test]
fn test_emulator() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    assert_eq!(owner(), emulator.contract.get_owner_id());
}

// OWNER FUNCTIONS

#[test]
fn test_set_owner_id() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), owner(), 0);

    emulator.contract.set_owner_id(bob());
    // Initial owner: owner
    assert_eq!(bob(), emulator.contract.get_owner_id());
}

#[test]
fn test_set_ft_contract_id(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), owner(), 0);

    let new_ft_contract_id = AccountId::new_unchecked("new_ft_contract_id".to_string());
    emulator.contract.set_ft_contract_id(new_ft_contract_id.clone());

    // Initial ft_contract_id: ft_contract_id
    assert_eq!(new_ft_contract_id, emulator.contract.get_ft_contract_id());
}

#[test]
fn test_set_nft_contract_id(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), owner(), 0);

    let new_nft_contract_id = AccountId::new_unchecked("new_nft_contract_id".to_string());
    emulator.contract.set_nft_contract_id(new_nft_contract_id.clone());

    // Initial nft_contract_id: nft_contract_id
    assert_eq!(new_nft_contract_id, emulator.contract.get_nft_contract_id());
}

#[test]
fn test_set_locking_days(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), owner(), 0);

    emulator.contract.set_locking_days(15);

    // Initial locking_days: 30
    assert_eq!(15, emulator.contract.get_locking_days());
}

#[test]
fn test_set_tuition_fee(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), owner(), 0);

    emulator.contract.set_tuition_fee(U128(200_000_000_000));

    // Initial tuition_fee: 100_000_000_000
    assert_eq!(200_000_000_000, emulator.contract.get_tuition_fee().0);
}

// CORE FUNCTIONS

// pay_tuition

#[test]
fn test_internal_pay_tuition() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    // Pay tuition - Required: 100_000_000_000, pay: 100_000_000_000
    let used_amount = contract.internal_pay_tuition(&token_id, 100_000_000_000);

    // Get enrolled data
    let enrolled_data = contract.nft_tuition_paid(token_id.clone()).unwrap();
    
    assert_eq!(100_000_000_000, used_amount);
    assert_eq!(&EnrolledDataJson {
        token_id,
        owner_id: None,
        tuition_fee: U128(100_000_000_000),
        start_time: None,
        unlock_at: None,
    }, &enrolled_data);
}

#[test]
fn test_internal_pay_tuition_more() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    // Pay tuition - Required: 100_000_000_000, pay: 150_000_000_000
    let used_amount = contract.internal_pay_tuition(&token_id, 150_000_000_000);

    // Get enrolled data
    let enrolled_data = contract.nft_tuition_paid(token_id.clone()).unwrap();
    
    assert_eq!(100_000_000_000, used_amount);
    assert_eq!(&EnrolledDataJson {
        token_id,
        owner_id: None,
        tuition_fee: U128(100_000_000_000),
        start_time: None,
        unlock_at: None,
    }, &enrolled_data);
}

#[test]
#[should_panic(expected = "ASAC: The amount is less than the tuition fee.")]
fn test_internal_pay_tuition_less() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    // Pay tuition - Required: 100_000_000_000, pay: 50_000_000_000
    contract.internal_pay_tuition(&token_id, 50_000_000_000);
}

#[test]
#[should_panic(expected = "ASAC: Token has all traits.")]
fn test_internal_pay_tuition_with_all_traits_nft(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    for i in 0..5 {
        // Start time: 29/4/2022 - 9h33'
        emulator.set_block_timestamp(1651199572000000000);
        emulator.contract.internal_pay_tuition(&token_id, 100_000_000_000);
        emulator.contract.internal_enroll(&token_id, &bob());
        emulator.update_context(alice(), bob(), 1);
        // Graduate time: 30/5/2022 - 14h30'
        emulator.set_block_timestamp(1653921001000001234);
        emulator.contract.graduate(token_id.clone());
        let nft_traits = emulator.contract.nft_traits(token_id.clone()).unwrap();
        assert_eq!(nft_traits.traits.len(),i+1);
    }
}

#[test]
#[should_panic(expected = "ASAC: The tuition is already paid.")]
fn test_internal_pay_tuition_twice(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    contract.internal_pay_tuition(&token_id, 100_000_000_000);
    contract.internal_pay_tuition(&token_id, 100_000_000_000);
}

// Enroll

#[test]
fn test_internal_enroll_with_correct_payment() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    // Pay tuition - Required: 100_000_000_000, pay: 100_000_000_000
    let used_amount = contract.internal_pay_tuition(&token_id, 100_000_000_000);
    assert_eq!(used_amount, 100_000_000_000);

    // Enroll
    let enrollment_result = contract.internal_enroll(&token_id, &bob());

    assert_eq!(true, enrollment_result);

    // Get enrolled data
    let enrolled_data = EnrolledData {
        owner_id: Some(bob()),
        tuition_fee: 100_000_000_000,
        start_time: Some(emulator.context.block_timestamp),
        unlock_at: Some(emulator.context.block_timestamp + (LOCKING_DAYS as u64)* ONE_DAY_IN_NANO),
    };
    assert_eq!(
        contract.enrolled_list.get(&token_id).unwrap(),
        enrolled_data
    );

    // Get enrolled data json
    let enrolled_data_json = contract.nft_tuition_paid(token_id.clone()).unwrap();
    
    assert_eq!(
        EnrolledDataJson::from(token_id, enrolled_data), 
        enrolled_data_json
    );
}

#[test]
#[should_panic(expected = "ASAC: No tuition paid.")]
fn test_internal_enroll_without_pay_tuition() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id = "NFT01".to_string();

    contract.internal_enroll(&token_id, &bob());
}

#[test]
#[should_panic(expected = "ASAC: The token was enrolling.")]
fn test_internal_enroll_2_times(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 100_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());
    emulator.contract.internal_enroll(&token_id, &bob());
}

// Withdraw
#[test]
fn test_withdraw_success() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());
    emulator.update_context(alice(), bob(), 1);

    emulator.contract.withdraw(token_id.clone());
    let enrolled_data = emulator.contract.enrolled_list.get(&token_id);
    assert!(enrolled_data.is_none());
}


#[test]
#[should_panic(expected = "ASAC: The given token does not belong to given account.")]
fn test_withdraw_with_incorrect_nft(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let mut token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());

    token_id = "NFT02".to_string();
    emulator.update_context(alice(), bob(), 1);
    emulator.contract.withdraw(token_id);
}

//  Graduate
#[test]
fn test_graduate_success() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());
    
    emulator.update_context(alice(), bob(), 1);
    // Start time: 29/4/2022 - 9h33'
    // Graduate time: 30/5/2022 - 14h30'
    emulator.set_block_timestamp(1653921001000001234);

    emulator.contract.graduate(token_id.clone());
}

#[test]
#[should_panic(expected = "ASAC: The given account has no token.")]
fn test_graduate_with_non_nft_owner(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());
    emulator.update_context(alice(), alice(), 1);
    // Start time: 29/4/2022 - 9h33'
    // Graduate time: 30/5/2022 - 14h30'
    emulator.set_block_timestamp(1653921001000001234);

    emulator.contract.graduate(token_id.clone());
}

#[test]
#[should_panic(expected = "ASAC: The given token does not belong to given account.")]
fn test_graduate_with_difference_nft_owner(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let mut token_id = "NFT02".to_string();
    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &alice());

    token_id = "NFT01".to_string();
    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());

    emulator.update_context(alice(), alice(), 1);
    // Start time: 29/4/2022 - 9h33'
    // Graduate time: 30/5/2022 - 14h30'
    emulator.set_block_timestamp(1653921001000001234);

    emulator.contract.graduate(token_id.clone());
}

#[test]
#[should_panic(expected = "ASAC: The token is in the training period.")]
fn test_graduate_on_training_period(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    emulator.contract.internal_pay_tuition(&"NFT01".to_string(), 10_000_000_000_000);
    emulator.contract.internal_enroll(&"NFT01".to_string(), &bob());
    
    emulator.update_context(alice(), bob(), 1);
    emulator.contract.graduate("NFT01".to_string());
}

#[test]
fn test_random_trait_first_time(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    let traits_unordered_set = emulator.contract.get_graduated_traits_or_default(&token_id);
    let random_trait = get_random_trait(&traits_unordered_set);
    assert_eq!(random_trait,Trait::Speaking);
}

#[test]
fn test_random_trait_second_time(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    let mut traits_unordered_set = emulator.contract.get_graduated_traits_or_default(&token_id);
    let mut random_trait = get_random_trait(&traits_unordered_set);
    traits_unordered_set.insert(&random_trait);
    random_trait = get_random_trait(&traits_unordered_set);
    assert_eq!(random_trait, Trait::Reading);
}

#[test]
fn test_random_trait_third_time(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    let mut traits_unordered_set = emulator.contract.get_graduated_traits_or_default(&token_id);
    let mut random_trait = get_random_trait(&traits_unordered_set);
    for i in 0..2 {
        traits_unordered_set.insert(&random_trait);
        random_trait = get_random_trait(&traits_unordered_set);
        println!("{} th random success",i+1);
    }
    assert_eq!(random_trait, Trait::Listening);
}


#[test]
fn test_random_trait_fourth_time(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    let mut traits_unordered_set = emulator.contract.get_graduated_traits_or_default(&token_id);
    let mut random_trait = get_random_trait(&traits_unordered_set);
    for i in 0..3 {
        traits_unordered_set.insert(&random_trait);
        random_trait = get_random_trait(&traits_unordered_set);
        println!("{} th random success",i+1);
    }
    assert_eq!(random_trait, Trait::Writing);
}

#[test]
#[should_panic(expected = "ASAC: The token has full traits.")]
fn test_random_trait_fifth_time(){
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let token_id = "NFT01".to_string();

    let mut traits_unordered_set = emulator.contract.get_graduated_traits_or_default(&token_id);
    let mut random_trait = get_random_trait(&traits_unordered_set);
    for i in 0..4 {
        traits_unordered_set.insert(&random_trait);
        random_trait = get_random_trait(&traits_unordered_set);
        println!("{} th random success",i+1);
    }
}

// VIEW FUNCTION

// nft_enrolled_for_owner
#[test]
fn test_nft_enrolled_for_owner() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;

    contract.internal_pay_tuition(&"NFT01".to_string(), 100_000_000_000);
    contract.internal_pay_tuition(&"NFT02".to_string(), 100_000_000_000);

    contract.internal_enroll(&"NFT01".to_string(), &bob());

    let enroll_nft = EnrolledDataJson {
        token_id: "NFT01".to_string(),
        owner_id: Some(bob()),
        tuition_fee: U128(100_000_000_000),
        start_time: Some(1651199572000000000),
        unlock_at: Some(1651199572000000000 + (LOCKING_DAYS as u64)* ONE_DAY_IN_NANO),
    };
    let enrolled_data = contract.nft_enrolled_for_owner(bob(), 0, 2);
    assert_eq!(enrolled_data[0], enroll_nft);
}

#[test]
fn test_nft_enrolled_supply_for_owner() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;

    contract.internal_pay_tuition(&"NFT01".to_string(), 100_000_000_000);
    contract.internal_pay_tuition(&"NFT02".to_string(), 100_000_000_000);

    contract.internal_enroll(&"NFT01".to_string(), &bob());
    contract.internal_enroll(&"NFT02".to_string(), &bob());
    
    let mut enroll_supply = contract.nft_enrolled_supply_for_owner(bob());
    assert_eq!(enroll_supply, 2);
    enroll_supply = contract.nft_enrolled_supply_for_owner(alice());
    assert_eq!(enroll_supply, 0);
}

#[test]
fn test_nft_enrolled_for_owner_with_no_data() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let contract = emulator.contract;

    let enrolled_data = contract.nft_enrolled_for_owner(bob(), 1, 2);
    assert_eq!(enrolled_data.len(), 0);
}

// nft_tuition_paid
#[test]
fn test_nft_tuition_paid() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);
    let mut contract = emulator.contract;
    let token_id_1 = "NFT01".to_string();
    let token_id_2 = "NFT02".to_string();

    contract.internal_pay_tuition(&token_id_1, 100_000_000_000);
    contract.internal_pay_tuition(&token_id_2, 1_000_000_000_000);
    contract.internal_enroll(&token_id_1, &bob());
    
    let expected_enroll_data_1 = EnrolledDataJson {
        token_id: token_id_1.clone(),
        owner_id: Some(bob()),
        tuition_fee: U128(100_000_000_000),
        start_time: Some(1651199572000000000),
        unlock_at: Some(1651199572000000000 + (LOCKING_DAYS as u64 )* ONE_DAY_IN_NANO),
    };

    let expected_enroll_data_2 = EnrolledDataJson {
        token_id: token_id_2.clone(),
        owner_id: None,
        tuition_fee: U128(100_000_000_000),
        start_time: None,
        unlock_at: None,
    };

    let enrolled_data = contract.nft_tuition_paid(token_id_1.clone()).unwrap();
    assert_eq!(expected_enroll_data_1, enrolled_data);

    let enrolled_data = contract.nft_tuition_paid(token_id_2.clone()).unwrap();
    assert_eq!(expected_enroll_data_2, enrolled_data);
}

#[test]
fn test_nft_traits() {
    let mut emulator = Emulator::default();
    emulator.update_context(alice(), bob(), 0);

    let token_id = "NFT01".to_string();

    emulator.contract.internal_pay_tuition(&token_id, 10_000_000_000_000);
    emulator.contract.internal_enroll(&token_id, &bob());
    
    emulator.update_context(alice(), bob(), 1);
    emulator.set_block_timestamp(1661566401000001234);

    emulator.contract.graduate(token_id.clone());
    let enrolled_data = emulator.contract.enrolled_list.get(&token_id);
    assert!(enrolled_data.is_none());

    // Test NFT traits
    let nft_traits = emulator.contract.nft_traits(token_id.clone()).unwrap();
    assert_eq!(
        nft_traits,
        TraitsJson {
            token_id: token_id.clone(),
            traits: vec![Trait::Speaking]
        }
    );
}