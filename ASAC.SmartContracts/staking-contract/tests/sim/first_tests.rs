use near_sdk::json_types::U128;
use near_sdk::serde_json::json;
use near_sdk_sim::DEFAULT_GAS;

use crate::utils::init;

#[test]
fn stake_unstake() {
    let (_root, contract, _ft_contract, team, user, nft_contract) = init();

    let result_add_contract = team.call(
        contract.account_id(),
        "add_contract",
        &json!({
            "nft_contract": "nft_contract".to_string(),
            "token_contract": "token_contract".to_string(),
            "reward_per_day": 100000000000 as u64,
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_add_contract.is_ok());

    let result_stake_nft = nft_contract.call(
        contract.account_id(),
        "nft_on_transfer",
        &json!({
            "sender_id": "user".to_string(), 
            "previous_owner_id": "foo".to_string(), 
            "token_id": "10".to_string(), 
            "msg": "".to_string()
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_stake_nft.is_ok());

    let result_unstake_nft = user.call(
        contract.account_id(),
        "unstake",
        &json!({
            "nft_contract": "nft_contract".to_string(), 
            "token_id": "10".to_string()
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_unstake_nft.is_ok());
}

#[test]
fn stake_claim() {
    let (root, contract, ft_contract, team, user, nft_contract) = init();

    let result_initial_mint = team.call(
        ft_contract.account_id(),
        "new_default_meta",
        &json!({
            "owner_id": contract.account_id(),
            "total_supply": U128::from(1_000_000_000),
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_initial_mint.is_ok());

    let result_add_contract = team.call(
        contract.account_id(),
        "add_contract",
        &json!({
            "nft_contract": "nft_contract".to_string(),
            "token_contract": "token_contract".to_string(),
            "reward_per_day": 100000000000 as u64,
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_add_contract.is_ok());

    let result_stake_nft = nft_contract.call(
        contract.account_id(),
        "nft_on_transfer",
        &json!({
            "sender_id": "user".to_string(), 
            "previous_owner_id": "foo".to_string(), 
            "token_id": "10".to_string(), 
            "msg": "".to_string()
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_stake_nft.is_ok());

    let mut root_runtime = root.borrow_runtime_mut();
    assert!(
        root_runtime.produce_blocks(120).is_ok(),
        "Couldn't produce blocks"
    );

    let result_claim = user.call(
        contract.account_id(),
        "claim",
        &json!({
            "nft_contract": "nft_contract".to_string()
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        0, // deposit
    );

    assert!(result_claim.is_ok());

    let result_claimed_tokens: String = user.view(
        ft_contract.account_id(),
        "ft_balance_of",
        &json!({
            "account_id": user.account_id()
        }).to_string().into_bytes(),
    ).unwrap_json();

    println!("{}", result_claimed_tokens);
}