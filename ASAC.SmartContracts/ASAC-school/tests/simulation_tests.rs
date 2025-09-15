use asac_school::{SchoolArgs, EnrolledDataJson, TraitsJson};
use near_primitives_core::hash::CryptoHash;
use near_sdk::{json_types::U128, serde_json::{self, json}};
use near_sdk_sim::{transaction::{SignedTransaction, ExecutionStatus}, to_nanos};

use crate::utils::*;

mod utils;

#[test]
fn test_init_contract() {
    let (school, _, asac_ft_contract, _, ft_contract, alice, _, _, _, _, _, owner, _, _) = init();

    // Verify the School contract.
    let owner_id = school_get_owner_id(&school.user_account);
    assert_eq!(owner_id, owner.account_id());

    let mut balance : U128 = ft_balance_of(&asac_ft_contract, &alice);
    assert_eq!(balance.0, ACCOUNT_RECEIVE_AMOUNT, "Alice ASAC FT balance does not match.");

    balance = ft_balance_of(&ft_contract, &alice);
    assert_eq!(balance.0, ACCOUNT_RECEIVE_AMOUNT, "Alice FT balance does not match.");
}

// Pay tuition
#[test]
fn test_pay_tuition(){
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    // Check Alice ASAC NFT.
    let token = nft_token(&asac_nft_contract, asac_nft_01);

    assert_eq!(asac_nft_01.clone(), token.token_id);
    assert_eq!(alice.account_id(), token.owner_id);

    // Get Alice ASAC FT Balance before transfering.
    let U128(balance_before) = ft_balance_of(&asac_ft_contract, &alice);

    // Deposit by transfering ASAC FT token.
    let outcome = ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE);
    print_result(&outcome);
    outcome.assert_success();

    // Get and check Alice ASAC FT Balance after transferred.
    let U128(balance_after) = ft_balance_of(&asac_ft_contract, &alice);

    assert_eq!(TUITION_FEE, balance_before - balance_after);
    
    // Declare the expected result.
    let expected_enroll_data = EnrolledDataJson {
        token_id: asac_nft_01.to_string(),
        owner_id: None,
        tuition_fee: U128(TUITION_FEE),
        start_time: None,
        unlock_at: None,
    };

    // Get enrolled_data and check.
    let enrolled_data = school_nft_tuition_paid(&school_account, asac_nft_01).unwrap();

    assert_eq!(expected_enroll_data.clone(), enrolled_data);

    let enrolled_list = school_nft_enrolled_for_owner(&school_account, &alice, 0, 10);

    assert_eq!(0, enrolled_list.len());
}

// Pay tuition with incorrect action (SchoolArgs.action) -> Cannot pay & refund balance.
#[test]
fn test_pay_tuition_with_incorrect_action() {
    let (school_contract, _, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    // Get Alice ASAC FT Balance before transfering.
    let U128(balance_before) = ft_balance_of(&asac_ft_contract, &alice);

    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, Some("just_for_fun"), TUITION_FEE).assert_success();
    let enrolled_data = school_nft_tuition_paid(&school_account, asac_nft_01);
    assert!(enrolled_data.is_none());

    // Get Alice ASAC FT Balance before transfering.
    let U128(balance_after) = ft_balance_of(&asac_ft_contract, &alice);

    assert_eq!(balance_before, balance_after);
}

// Transferring the exact right amount of $ASAC is accepted and tuition is marked as paid.
#[test]
fn test_transfer_success(){
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, root) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    // Deposit by transfering ASAC FT token.
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    
    // Get and check the owner of Alice ASAC NFT before transfering.
    let mut alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, alice.account_id());

    // Alice transfers her ASAC NFT to the School.
    let outcome = nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll");
    
    print_gas_burnt(&outcome, "nft_transfer_call");
    print_result(&outcome);

    outcome.assert_success();

    // Get and check the owner of Alice ASAC NFT after transferred.
    alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, school_account.account_id());

    // Declare the expected result.
    let expected_enroll_data = EnrolledDataJson {
        token_id: asac_nft_01.to_string(),
        owner_id: Some(alice.account_id()),
        tuition_fee: U128(TUITION_FEE),
        start_time: Some(get_block_timestamp(&root)),
        unlock_at: Some(get_block_timestamp(&root) + to_nanos(LOCKING_DAYS as u64)),
    };

    // Get enrolled_data and check.alice
    let enrolled_data = school_nft_tuition_paid(&school_account, asac_nft_01).unwrap();
    let enrolled_list = school_nft_enrolled_for_owner(&school_account, &alice, 0, 10);

    assert_eq!(enrolled_data, enrolled_list[0]);
    assert_enrolled_data_json(&expected_enroll_data, &enrolled_data);
}

// Transferring more $ASAC than needed is accepted, tuition is marked as paid and the rest is refunded
#[test]
fn test_transfer_more_than_needed(){
    let (school_contract, _, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    // Get Alice ASAC FT Balance before transfering.
    let U128(balance_before) = ft_balance_of(&asac_ft_contract, &alice);

    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE*10).assert_success();

    // Get Alice ASAC FT Balance before transfering.
    let U128(balance_after) = ft_balance_of(&asac_ft_contract, &alice);

    assert_eq!(balance_before, balance_after + TUITION_FEE);
}

// Transferring non $ASAC FT is rejected
#[test]
fn test_tranfer_non_asac_ft_token(){
    let (school_contract, _, _, _, ft_contract, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let nft_01 = "NFT01";
    let asac_nft_01 = "ASAC_NFT01";

    let mut outcome = ft_transfer_call_asac(&ft_contract, &alice, &school_account, nft_01, None, TUITION_FEE);
    assert_one_error(outcome, "ASAC: Only supports the asac_ft fungible token contract");
    
    outcome = ft_transfer_call_asac(&ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE);
    assert_one_error(outcome, "ASAC: Only supports the asac_ft fungible token contract");
}

// Transferring ASAC without paying tuition is rejected
#[test]
fn test_transfer_asac_without_paying_tuition_fee(){
    let (school_contract, asac_nft_contract, _, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    let outcome = nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll");
    assert_one_error(outcome, "ASAC: No tuition paid.");

    let alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, alice.account_id());
}

// Transferring $ASAC less than the tuition fee is rejected
#[test]
fn test_transfer_asac_token_less_than_tuition_fee(){
    let (school_contract, _, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    let outcome = ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE - 1);
    assert_one_error(outcome, "ASAC: The amount is less than the tuition fee.");
}

// Transferring $ASAC for a token that already had tuition paid is rejected
#[test]
fn test_transfer_asac_for_tuition_paid_token() {
    let (school_contract, _, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";

    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    
    let alice_asac_ft_balance_before = ft_balance_of(&asac_ft_contract, &alice);
    
    let outcome =  ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE);
    assert_one_error(outcome, "ASAC: The tuition is already paid.");
    
    let alice_asac_ft_balance_after = ft_balance_of(&asac_ft_contract, &alice);

    assert_eq!(alice_asac_ft_balance_after, alice_asac_ft_balance_before);
}

// Transferring an ASAC that has all traits is rejected
#[test]
fn test_transfer_4_traits_nft(){
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice";
    let school_contract_id =school_account.account_id().to_string();
    let asac_ft_contract_id = asac_ft_contract.account_id().to_string(); 
    let school_args = SchoolArgs {
        action: "pay_tuition".to_string(),
        token_id : Some(asac_nft_01.to_string())
    };
    let school_args_json = serde_json::to_string(&school_args).unwrap();

    let alice_balance_before = ft_balance_of(&asac_ft_contract, &alice);
    let mut root_runtime = root.borrow_runtime_mut();
    let mut i : u64 = 3;
    for _ in 0..4 {
        let mut _res = root_runtime.resolve_tx(SignedTransaction::call(
            i, 
            alice_account_id.to_string(), 
            asac_ft_contract.account_id().to_string(), 
            &alice_signer.clone(), 
            1, 
            "ft_transfer_call".into(), 
            json!({
                "receiver_id": school_account.account_id(),
                "amount": U128(TUITION_FEE),
                "msg" : school_args_json
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));
    
        _res = root_runtime.resolve_tx(SignedTransaction::call(
            i+1, 
            alice_account_id.to_string(), 
            asac_nft_contract.account_id().to_string(), 
            &alice_signer.clone(), 
            1, 
            "nft_transfer_call".into(), 
            json!({
                "receiver_id": school_account.account_id(),
                "token_id": asac_nft_01.to_string(),
                "msg" : "enroll".to_string()
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));

        assert!(
            root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
            "Couldn't produce blocks"
        );

        _res =  root_runtime.resolve_tx(SignedTransaction::call(
            i+2, 
            alice_account_id.to_string(), 
            school_contract_id.clone(), 
            &alice_signer.clone(), 
            1, 
            "graduate".into(), 
            json!({
                "token_id": asac_nft_01.to_string()
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));

        i+=3;
    }

    let nft_traits: Option<TraitsJson> = root_runtime.view_method_call(
        &school_contract_id, 
        "nft_traits", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert_eq!(nft_traits.unwrap().traits.len(), 4);

    let res = root_runtime.resolve_tx(SignedTransaction::call(
        i+1, 
        alice_account_id.to_string(), 
        asac_ft_contract.account_id().to_string(), 
        &alice_signer.clone(), 
        1, 
        "ft_transfer_call".into(), 
        json!({
            "receiver_id": school_account.account_id(),
            "amount": U128(TUITION_FEE),
            "msg" : school_args_json
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));

    let (_, res_outcome) = res.unwrap();

    println!("{:?}", res_outcome);
    assert_eq!(
        format!("{:?}", res_outcome.status),
        "SuccessValue(`\"0\"`)"
    );

    let alice_balance_after: U128 = root_runtime.view_method_call(
        &asac_ft_contract_id,
        "ft_balance_of",
        &json!({
            "account_id": alice.account_id()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert_eq!(alice_balance_before.0 - alice_balance_after.0, TUITION_FEE * 4);

    let enrolled_data : Option<EnrolledDataJson>= root_runtime.view_method_call(
        &school_contract_id, 
        "nft_tuition_paid", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert!(enrolled_data.is_none());
}
// Withdrawing an ASAC by the original owner returns it to the owners wallet
#[test]
fn test_withdraw_success() {
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01  = "ASAC_NFT01";

    // Transfer to ASAC school 
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let mut alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, school_account.account_id());

    // Withdraw
    let outcome = school_withdraw(&school_account, &alice, asac_nft_01);
    outcome.assert_success();

    // Assert nft_owner is alice
    alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, alice.account_id());
    
    // Assert token is removed in school contract
    let enrolled_data = school_nft_tuition_paid(&school_account, asac_nft_01);
    assert!(enrolled_data.is_none());
}

// Withdrawing an ASAC by not the original owner of the token is rejected
#[test]
fn test_withdraw_with_not_nft_owner_account(){
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, bob, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01  = "ASAC_NFT01";

    // Transfer to ASAC school 
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let enrolled_data_before = school_nft_tuition_paid(&school_account, asac_nft_01);

    // Withdraw
    let outcome = school_withdraw(&school_account, &bob, asac_nft_01);
    assert_one_error(outcome, "ASAC: The given account has no token.");

    let alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, school_account.account_id());

    let enrolled_data_after = school_nft_tuition_paid(&school_account, asac_nft_01);
    assert_eq!(enrolled_data_before, enrolled_data_after);
}

// Withdraw an ASAC, then try to transfer it again without paying tuition is rejected, because no tuition is paid
#[test]
fn test_withdraw_success_and_enroll_without_tuition_paid(){
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, _) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01  = "ASAC_NFT01";

    // Transfer to ASAC school 
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    // Withdraw
    school_withdraw(&school_account, &alice, asac_nft_01).assert_success();

    let outcome = nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll");

    assert_one_error(outcome, "ASAC: No tuition paid.");
    
    // Assert transfer fail
    let alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, alice.account_id());
}

// Withdraw an ASAC, then pay tuition again and then enrol it again, is successful, and the ASAC is enrolled with the new transfer time as the starting point
#[test]
fn test_withdraw_success_and_transfer_again(){
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, _, _, _, _, _, _, _, root) = init();
    let school_account = school_contract.user_account;
    let asac_nft_01  = "ASAC_NFT01";

    // Transfer to ASAC school 
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    // Withdraw
    school_withdraw(&school_account, &alice, asac_nft_01).assert_success();

    // Transfer again
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();
    
    // Assert transfer success
    let alice_nft_token = nft_token(&asac_nft_contract, asac_nft_01);
    assert_eq!(alice_nft_token.owner_id, school_account.account_id());

    // Declare the expected result.
    let current_time = get_block_timestamp(&root);
    let expected_enroll_data = EnrolledDataJson {
        token_id: asac_nft_01.to_string(),
        owner_id: Some(alice.account_id()),
        tuition_fee: U128(TUITION_FEE),
        start_time: Some(current_time),
        unlock_at: Some(current_time + to_nanos(LOCKING_DAYS as u64)),
    };

    // Get enrolled_data and check.
    let enrolled_data = school_nft_tuition_paid(&school_account, asac_nft_01).unwrap();
    let enrolled_list = school_nft_enrolled_for_owner(&school_account, &alice, 0, 10);

    assert_eq!(enrolled_data, enrolled_list[0]);
    assert_enrolled_data_json(&expected_enroll_data, &enrolled_data);
}

// Withdrawing an ASAC after it could graduate is successful and tuition and progress is still lost.
#[test]
fn test_withdraw_after_graduate_success() {
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice".to_string();
    let school_contract_id = school_account.account_id().to_string();

    // Deposit by transfering ASAC FT token.
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let mut root_runtime = root.borrow_runtime_mut();
    assert!(
        root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
        "Couldn't produce blocks"
    );

    let mut _res = root_runtime.resolve_tx(SignedTransaction::call(
        3, 
        alice_account_id.clone(), 
        school_contract_id.clone(), 
        &alice_signer.clone(), 
        1, 
        "graduate".into(), 
        json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));

    _res = root_runtime.resolve_tx(SignedTransaction::call(
        4,
        alice_account_id,
        school_contract_id.clone(),
        &alice_signer.clone(),
        1,
        "withdraw".into(),
        json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));
    let (_, res_outcome) = _res.unwrap();
    assert!(
        format!("{:?}", res_outcome.status).contains("ASAC: The given account has no token.")
    );
}

#[test]
fn test_graduate_success() {
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice".to_string();
    let school_contract_id = school_account.account_id().to_string();

    // Deposit by transfering ASAC FT token.
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let mut root_runtime = root.borrow_runtime_mut();
    assert!(
        root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
        "Couldn't produce blocks"
    );

    let res = root_runtime.resolve_tx(SignedTransaction::call(
        3, 
        alice_account_id, 
        school_contract_id.clone(), 
        &alice_signer.clone(), 
        1, 
        "graduate".into(), 
        json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));
    let (_, res_outcome) = res.unwrap();
    assert_eq!(res_outcome.status, ExecutionStatus::SuccessValue(vec![]));

    // Check Alice ASAC NFT.
    let token = nft_token_runtime(&root_runtime, &asac_nft_contract, asac_nft_01);
    assert_eq!(school_account.account_id(), token.owner_id);

    let nft_traits: Option<TraitsJson> = root_runtime.view_method_call(
        &school_contract_id, 
        "nft_traits", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert_eq!(nft_traits.unwrap().traits.len(), 1);

    let enrolled_data : Option<EnrolledDataJson>= root_runtime.view_method_call(
        &school_contract_id, 
        "nft_tuition_paid", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert!(enrolled_data.is_none());
} 

// Graduate an ASAC, then enrolling it again without tuition is rejected because no tuition is paid
#[test]
fn test_graduate_and_enroll_again_without_paying_tuition() {
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice".to_string();
    let school_contract_id = school_account.account_id().to_string();

    // Deposit by transfering ASAC FT token.
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let mut root_runtime = root.borrow_runtime_mut();
    assert!(
        root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
        "Couldn't produce blocks"
    );

    let mut res = root_runtime.resolve_tx(SignedTransaction::call(
        3, 
        alice_account_id.clone(), 
        school_contract_id.clone(), 
        &alice_signer.clone(), 
        1, 
        "graduate".into(), 
        json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));
    let (_, res_outcome) = res.unwrap();
    assert_eq!(res_outcome.status, ExecutionStatus::SuccessValue(vec![]));

    res = root_runtime.resolve_tx(SignedTransaction::call(
        4, 
        alice_account_id, 
        asac_nft_contract.account_id().to_string(), 
        &alice_signer.clone(), 
        1, 
        "nft_transfer_call".into(), 
        json!({
            "receiver_id": school_account.account_id(),
            "token_id": asac_nft_01.to_string(),
            "msg" : "enroll".to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));
    let (_, res_outcome) = res.unwrap();
    assert_eq!(
        format!("{:?}", res_outcome.status),
        "SuccessValue(`false`)"
    );

    let enrolled_data : Option<EnrolledDataJson>= root_runtime.view_method_call(
        &school_contract_id, 
        "nft_tuition_paid", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert!(enrolled_data.is_none());
} 

// Graduate an ASAC, then pay tuition and enrol it again is successful with the new enrolment time as the starting point
#[test]
fn test_graduate_and_enroll_again_success(){
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice".to_string();
    let school_contract_id = school_account.account_id().to_string();
    let school_args = SchoolArgs {
        action: "pay_tuition".to_string(),
        token_id : Some(asac_nft_01.to_string())
    };
    let school_args_json = serde_json::to_string(&school_args).unwrap();

    // Deposit by transfering ASAC FT token.
    ft_transfer_call_asac(&asac_ft_contract, &alice, &school_account, asac_nft_01, None, TUITION_FEE).assert_success();
    nft_transfer_call(&asac_nft_contract, &alice, &school_account, asac_nft_01, None, None, "enroll").assert_success();

    let mut root_runtime = root.borrow_runtime_mut();
    assert!(
        root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
        "Couldn't produce blocks"
    );

    let mut _res =  root_runtime.resolve_tx(SignedTransaction::call(
        3, 
        alice_account_id.clone(), 
        school_contract_id.clone(), 
        &alice_signer.clone(), 
        1, 
        "graduate".into(), 
        json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));

    assert!(
        root_runtime.produce_blocks(1).is_ok(),
        "Couldn't produce blocks"
    );

    _res = root_runtime.resolve_tx(SignedTransaction::call(
        4, 
        alice_account_id.clone(), 
        asac_ft_contract.account_id().to_string(), 
        &alice_signer.clone(), 
        1, 
        "ft_transfer_call".into(), 
        json!({
            "receiver_id": school_account.account_id(),
            "amount": U128(TUITION_FEE),
            "msg" : school_args_json
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));

    let current_time = root_runtime.current_block().block_timestamp;

    _res = root_runtime.resolve_tx(SignedTransaction::call(
        5, 
        alice_account_id.clone(), 
        asac_nft_contract.account_id().to_string(), 
        &alice_signer.clone(), 
        1, 
        "nft_transfer_call".into(), 
        json!({
            "receiver_id": school_account.account_id(),
            "token_id": asac_nft_01.to_string(),
            "msg" : "enroll".to_string()
        }).to_string().as_bytes().to_vec(), 
        DEFAULT_GAS,
        CryptoHash::default()
    ));
    let (_, res_outcome) = _res.unwrap();
    assert_eq!(
        format!("{:?}", res_outcome.status),
        "SuccessValue(`true`)"
    );

    let enrolled_data : Option<EnrolledDataJson>= root_runtime.view_method_call(
        &school_contract_id, 
        "nft_tuition_paid", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    let enrolled_data = enrolled_data.unwrap();

    let expected_enroll_data = EnrolledDataJson {
        token_id: asac_nft_01.to_string(),
        owner_id: Some(alice.account_id()),
        tuition_fee: U128(TUITION_FEE),
        start_time: Some(current_time),
        unlock_at: Some(current_time + to_nanos(locking_days as u64)),
    };
    
    let enrolled_list : Vec<EnrolledDataJson> = root_runtime.view_method_call(
        &school_contract_id, 
        "nft_enrolled_for_owner", 
        &json!({
            "account_id": alice_account_id,
            "from_index": 0,
            "limit" : 10
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();

    assert_eq!(enrolled_data, enrolled_list[0]);
    assert_enrolled_data_json(&expected_enroll_data, &enrolled_data);
}

// Graduating an ASAC 4 times (each time paying tuition) means it will guaranteed to have all 4 traits
#[test]
fn test_graduate_four_times(){
    let locking_days = LOCKING_DAYS_SMALL;
    let (school_contract, asac_nft_contract, asac_ft_contract, _, _, alice, alice_signer, _, _, _, _, _, _, root) = init_with_config(locking_days);
    let school_account = school_contract.user_account;
    let asac_nft_01 = "ASAC_NFT01";
    let alice_account_id = "alice";
    let school_contract_id = school_account.account_id().to_string();
    let school_args = SchoolArgs {
        action: "pay_tuition".to_string(),
        token_id : Some(asac_nft_01.to_string())
    };
    let school_args_json = serde_json::to_string(&school_args).unwrap();

    let mut root_runtime = root.borrow_runtime_mut();
    let mut i : u64 = 3;
    for _ in 0..4 {
        let mut _res = root_runtime.resolve_tx(SignedTransaction::call(
            i, 
            alice_account_id.to_string(), 
            asac_ft_contract.account_id().to_string(), 
            &alice_signer.clone(), 
            1, 
            "ft_transfer_call".into(), 
            json!({
                "receiver_id": school_account.account_id(),
                "amount": U128(TUITION_FEE),
                "msg" : school_args_json
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));
    
        _res = root_runtime.resolve_tx(SignedTransaction::call(
            i+1, 
            alice_account_id.to_string(), 
            asac_nft_contract.account_id().to_string(), 
            &alice_signer.clone(), 
            1, 
            "nft_transfer_call".into(), 
            json!({
                "receiver_id": school_account.account_id(),
                "token_id": asac_nft_01.to_string(),
                "msg" : "enroll".to_string()
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));

        assert!(
            root_runtime.produce_blocks(ONE_DAY_TO_SECONDS * (locking_days as u64)).is_ok(),
            "Couldn't produce blocks"
        );

        _res =  root_runtime.resolve_tx(SignedTransaction::call(
            i+2, 
            alice_account_id.to_string(), 
            school_contract_id.clone(), 
            &alice_signer.clone(), 
            1, 
            "graduate".into(), 
            json!({
                "token_id": asac_nft_01.to_string()
            }).to_string().as_bytes().to_vec(), 
            DEFAULT_GAS,
            CryptoHash::default()
        ));

        i+=3;
    }

    assert!(
        root_runtime.produce_blocks(1).is_ok(),
        "Couldn't produce blocks"
    );

    let nft_traits: Option<TraitsJson> = root_runtime.view_method_call(
        &school_contract_id, 
        "nft_traits", 
        &json!({
            "token_id": asac_nft_01.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();
    assert_eq!(nft_traits.unwrap().traits.len(), 4);

     // Check Alice ASAC NFT.
     let token = nft_token_runtime(&root_runtime, &asac_nft_contract, asac_nft_01);
     assert_eq!(alice.account_id(), token.owner_id);
}