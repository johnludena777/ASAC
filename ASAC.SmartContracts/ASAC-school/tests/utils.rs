
use std::cell::{RefCell, RefMut};
use std::rc::Rc;

use asac_school::{SchoolContractContract as SchoolContract, EnrolledDataJson, SchoolArgs};
use near_contract_standards::non_fungible_token::metadata::TokenMetadata;
use near_contract_standards::non_fungible_token::{Token, TokenId};
use near_sdk::json_types::U128;
use near_sdk::serde_json;
use near_sdk::{serde_json::json, AccountId, Balance};
use near_sdk_sim::near_crypto::{KeyType, InMemorySigner, Signer};
use near_sdk_sim::runtime::{GenesisConfig, RuntimeStandalone};
use near_sdk_sim::state_record::StateRecord;
use near_primitives_core::account::{Account as PrimitiveAccount, AccessKey};
use near_sdk_sim::transaction::ExecutionStatus;
use near_sdk_sim::{
    deploy, to_yocto, ContractAccount, ExecutionResult, UserAccount,
    STORAGE_AMOUNT,
};

near_sdk_sim::lazy_static_include::lazy_static_include_bytes! {
    SCHOOL_WASM_BYTES => "../out/asac_school.wasm",
    NFT_WASM_BYTES => "../out/non_fungible_token.wasm",
    FT_WASM_BYTES => "../out/fungible_token.wasm",
}

pub const DEFAULT_GAS: u64 = near_sdk_sim::DEFAULT_GAS;
pub const SCHOOL_CONTRACT_ID: &str = "asac_school";
pub const ASAC_FT_CONTRACT_ID: &str = "asac_ft";
pub const ASAC_NFT_CONTRACT_ID: &str = "asac_nft";
pub const FT_CONTRACT_ID: &str = "ft";
pub const NFT_CONTRACT_ID: &str = "nft";

pub const LOCKING_DAYS: u32 = 30;
pub const LOCKING_DAYS_SMALL: u32 = 1;
pub const ONE_DAY_TO_SECONDS: u64 = 86_400;
pub const TUITION_FEE: Balance = 100_000_000_000;
pub const TOTAL_SUPPLY: Balance = 100_000_000_000_000_000_000_000_000_000;
pub const ACCOUNT_RECEIVE_AMOUNT: Balance = 1_000_000_000_000_000_000_000_000;
pub const ACCEPTED_DIFFERENT_TIME_IN_NANOSECOND: u64 = 20_000_000_000; // 20 seconds

pub fn init() -> (
    ContractAccount<SchoolContract>,
    UserAccount,
    UserAccount,
    UserAccount,
    UserAccount,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
) {
    init_with_config(LOCKING_DAYS)
}

/// The owner of Market & NFT contracts is alice.
pub fn init_with_config(locking_days: u32) -> (
    ContractAccount<SchoolContract>,
    UserAccount,
    UserAccount,
    UserAccount,
    UserAccount,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
    InMemorySigner,
    UserAccount,
) {
    let mut genesis = near_sdk_sim::runtime::GenesisConfig::default(); 
    genesis.genesis_time = 1651199572000000000;
    genesis.block_prod_time = 1_000_123_456;

    let root_account_id = account_from("root");
    let signer = genesis.init_root_signer("root");

    let alice_signer = InMemorySigner::from_seed("alice", KeyType::ED25519, "aloha");
    add_signer(&mut genesis, "alice", alice_signer.clone());
    let bob_signer = InMemorySigner::from_seed("bob", KeyType::ED25519, "aloha");
    add_signer(&mut genesis, "bob", bob_signer.clone());
    let carol_signer = InMemorySigner::from_seed("carol", KeyType::ED25519, "aloha");  
    add_signer(&mut genesis, "carol", carol_signer.clone());
    let owner_signer = InMemorySigner::from_seed("owner", KeyType::ED25519, "aloha");
    add_signer(&mut genesis, "owner", owner_signer.clone());
    
    let runtime = RuntimeStandalone::new_with_store(genesis);
    let runtime_rc = &Rc::new(RefCell::new(runtime));
    let root = UserAccount::new (runtime_rc, root_account_id, signer );
    let alice = UserAccount::new (runtime_rc, account_from("alice"), alice_signer.clone());
    let bob = UserAccount::new (runtime_rc, account_from("bob"), bob_signer.clone());
    let carol = UserAccount::new (runtime_rc, account_from("carol"), carol_signer.clone());
    let owner = UserAccount::new (runtime_rc, account_from("owner"), owner_signer.clone());

    let ft_account = account_from(FT_CONTRACT_ID);
    let asac_ft_account = account_from(ASAC_FT_CONTRACT_ID);
    let nft_account = account_from(NFT_CONTRACT_ID);
    let asac_nft_account = account_from(ASAC_NFT_CONTRACT_ID);
    let school_account = account_from(SCHOOL_CONTRACT_ID);

    // Deploy FT Contract
    let ft_contract = root.deploy_and_init(
        &FT_WASM_BYTES,
        ft_account.clone(),
        "new_default_meta",
        &json!({
            "owner_id": owner.account_id(),
            "total_supply": U128(TOTAL_SUPPLY)
        })
        .to_string()
        .as_bytes(),
        STORAGE_AMOUNT,
        DEFAULT_GAS,
    );

    // Deploy ASAC FT Contract
    let asac_ft_contract = root.deploy_and_init(
        &FT_WASM_BYTES,
        asac_ft_account.clone(),
        "new_default_meta",
        &json!({
            "owner_id": owner.account_id(),
            "total_supply": U128(TOTAL_SUPPLY)
        })
        .to_string()
        .into_bytes(),
        STORAGE_AMOUNT,
        DEFAULT_GAS,
    );

    // Deploy NFT Contract
    let nft_contract = root.deploy_and_init(
        &NFT_WASM_BYTES,
        nft_account.clone(),
        "new_default_meta",
        &json!({
            "owner_id": owner.account_id(),
        })
        .to_string()
        .into_bytes(),
        STORAGE_AMOUNT,
        DEFAULT_GAS,
    );

    // Deploy ASAC NFT Contract
    let asac_nft_contract = root.deploy_and_init(
        &NFT_WASM_BYTES,
        asac_nft_account.clone(),
        "new_default_meta",
        &json!({
            "owner_id": owner.account_id(),
        })
        .to_string()
        .into_bytes(),
        STORAGE_AMOUNT,
        DEFAULT_GAS,
    );

    // Deploy School Contract
    let school_contract = deploy!(
        contract: SchoolContract,
        contract_id: &school_account.clone(),
        bytes: &SCHOOL_WASM_BYTES,
        signer_account: root,
        init_method: new(
            owner.account_id(),
            asac_ft_account.clone(),
            asac_nft_account.clone(),
            locking_days,
            U128(TUITION_FEE)
        )
    );

    // Storage deposit
    ft_storage_deposit(&ft_contract, &root, &nft_contract);
    ft_storage_deposit(&ft_contract, &root, &asac_nft_contract);
    ft_storage_deposit(&ft_contract, &root, &school_contract.user_account);
    ft_storage_deposit(&ft_contract, &root, &alice);
    ft_storage_deposit(&ft_contract, &root, &bob);
    ft_storage_deposit(&ft_contract, &root, &carol);
    ft_storage_deposit(&asac_ft_contract, &root, &nft_contract);
    ft_storage_deposit(&asac_ft_contract, &root, &asac_nft_contract);
    ft_storage_deposit(&asac_ft_contract, &root, &school_contract.user_account);
    ft_storage_deposit(&asac_ft_contract, &root, &alice);
    ft_storage_deposit(&asac_ft_contract, &root, &bob);
    ft_storage_deposit(&asac_ft_contract, &root, &carol);

    // Transfer ft token to owner
    ft_transfer(&ft_contract, &owner, &alice, U128(ACCOUNT_RECEIVE_AMOUNT), None);
    ft_transfer(&ft_contract, &owner, &bob, U128(ACCOUNT_RECEIVE_AMOUNT), None);
    ft_transfer(&ft_contract, &owner, &carol, U128(ACCOUNT_RECEIVE_AMOUNT), None);
    ft_transfer(&asac_ft_contract, &owner, &alice, U128(ACCOUNT_RECEIVE_AMOUNT), None);
    ft_transfer(&asac_ft_contract, &owner, &bob, U128(ACCOUNT_RECEIVE_AMOUNT), None);
    ft_transfer(&asac_ft_contract, &owner, &carol, U128(ACCOUNT_RECEIVE_AMOUNT), None);

    // Mint NFT 
    let default_token_metadata = TokenMetadata {
        title: None,
        description: None, 
        media: None, 
        media_hash: None, 
        copies: None,
        issued_at: None,
        expires_at: None,
        starts_at: None,
        updated_at: None,
        extra: None,
        reference: None,
        reference_hash: None,
    }; 

    
    nft_mint(&nft_contract, 
        &owner, 
        "NFT01".to_string(), 
        &alice, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT02".to_string(), 
        &alice, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT03".to_string(), 
        &alice, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT04".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT05".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT06".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT07".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT08".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );
    nft_mint(&nft_contract, 
        &owner, 
        "NFT09".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );

    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT01".to_string(), 
        &alice, 
        default_token_metadata.clone()
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT02".to_string(), 
        &alice, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT03".to_string(), 
        &alice, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT04".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT05".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT06".to_string(), 
        &bob, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT07".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT08".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );
    nft_mint(&asac_nft_contract, 
        &owner, 
        "ASAC_NFT09".to_string(), 
        &carol, 
        default_token_metadata.clone(),
    );

    (
        school_contract,
        asac_nft_contract,
        asac_ft_contract,
        nft_contract,
        ft_contract,
        alice,
        alice_signer,
        bob,
        bob_signer,
        carol,
        carol_signer,
        owner,
        owner_signer,
        root,
    )
}

// Utilities
pub fn add_signer(genesis: &mut GenesisConfig, account_id: &str, signer: InMemorySigner) {
    genesis.state_records.push(StateRecord::Account {
        account_id: account_id.to_string(),
        account: PrimitiveAccount {
            amount: to_yocto("6000"),
            locked: 0,
            code_hash: Default::default(),
            storage_usage: 0,
        },
    });
    genesis.state_records.push(StateRecord::AccessKey {
        account_id: account_id.to_string(),
        public_key: signer.clone().public_key(),
        access_key: AccessKey::full_access(),
    });
}
pub fn account_from(s: &str) -> AccountId {
    AccountId::new_unchecked(s.to_string())
}

pub fn diff(n1: u128, n2: u128) -> u128 {
    if n1 > n2 {
        return n1 - n2;
    }

    n2 - n1
}

pub fn print_result(result: &ExecutionResult) {
    println!("{:?}", result);
    println!("{:?}", result.promise_results());

    for receipt_result in result.get_receipt_results() {
        if let Some(receipt_result) = receipt_result {
            print_result(&receipt_result);
        }
    }
}

pub fn print_gas_burnt(result: &ExecutionResult, msg: &str) {
    println!(
        "[{}] Gas burnt: {} TeraGas",
        msg,
        result.gas_burnt().0 as f64 / 1e12
    );
}

pub fn get_block_timestamp(root: &UserAccount) -> u64 {
    root.borrow_runtime().current_block().block_timestamp
}

pub fn assert_one_error(outcome: ExecutionResult, error_type: &str) {
    assert_eq!(outcome.promise_errors().len(), 1);
    assert_error_type(outcome, error_type);
}

pub fn assert_error_type(outcome: ExecutionResult, error_type: &str) {
    // assert error type
    if let ExecutionStatus::Failure(error) = &outcome.promise_errors().remove(0).unwrap().outcome().status {
        println!("Excute error: {}", error.to_string());
        assert!(error.to_string().contains(error_type));
    } else {
        unreachable!()
    }
}

pub fn assert_enrolled_data_json(expected: &EnrolledDataJson, actual: &EnrolledDataJson) {
    assert_eq!(expected.token_id, actual.token_id);
    assert_eq!(expected.owner_id, actual.owner_id);
    assert_eq!(expected.tuition_fee, actual.tuition_fee);
    
    
    if let Some(expected_start_time) = expected.start_time {
        let actual_start_time = actual.start_time.unwrap();
        assert!(
            diff(
                expected_start_time.into(), 
                actual_start_time.into()
            ) <= ACCEPTED_DIFFERENT_TIME_IN_NANOSECOND.into()
        );

        let expected_unlock_at = expected.unlock_at.unwrap();
        let actual_unlock_at = actual.unlock_at.unwrap();
        assert!(
            diff(
                expected_unlock_at.into(), 
                actual_unlock_at.into()
            ) <= ACCEPTED_DIFFERENT_TIME_IN_NANOSECOND.into()
        );

        assert_eq!(expected_unlock_at - expected_start_time, actual_unlock_at - actual_start_time);
    } else {
        assert_eq!(expected.start_time, actual.start_time);
        assert_eq!(expected.unlock_at, actual.unlock_at);
    }
}

// Contract Methods

pub fn school_get_owner_id(
    school: &UserAccount,
) -> AccountId {
    let traits : AccountId = school
        .view(
            school.account_id(),
            "get_owner_id",
            &json!({}).to_string().into_bytes()
        ).unwrap_json();
    traits
}

pub fn school_withdraw(
    school: &UserAccount,
    signer: &UserAccount,
    token_id: &str
) -> ExecutionResult{
    signer.call(
        school.account_id(),
        "withdraw",
        &json!({
            "token_id": token_id.to_string(),
        }).to_string()
        .into_bytes(),
        DEFAULT_GAS,
        1
    )
}

pub fn school_nft_tuition_paid(
    school : &UserAccount,
    token_id: &str
) -> Option<EnrolledDataJson>{
    let enrolled_data_json : Option<EnrolledDataJson> = school
        .view(
            school.account_id(),
            "nft_tuition_paid",
            &json!({
                "token_id": token_id.to_string(),
            }).to_string().into_bytes()
        ).unwrap_json();
    enrolled_data_json
} 

pub fn school_nft_enrolled_for_owner(
    school: &UserAccount,
    account: &UserAccount,
    from_index: u32,
    limit: u32
) -> Vec<EnrolledDataJson> {
    let enrolled_datas : Vec<EnrolledDataJson> = school
        .view(
            school.account_id(),
            "nft_enrolled_for_owner",
            &json!({
                "account_id": account.account_id(),
                "from_index": from_index,
                "limit" : limit
            }).to_string()
            .into_bytes(),
        ).unwrap_json();
    enrolled_datas
}

pub fn nft_mint(
    nft_contract: &UserAccount,
    signer: &UserAccount,
    token_id: TokenId,
    receiver: &UserAccount,
    token_metadata: TokenMetadata,
) -> ExecutionResult{
    signer.call(
        nft_contract.account_id(),
        "nft_mint",
        &json!({
            "token_id": token_id,
            "receiver_id" : receiver.account_id(),
            "token_metadata": token_metadata
        }).to_string()
        .into_bytes(),
        DEFAULT_GAS,
        to_yocto("1")
    )
}

pub fn nft_token(
    nft_contract: &UserAccount,
    token_id: &str,
)-> Token {
    let nft_token: Token = nft_contract
        .view(
            nft_contract.account_id(),
            "nft_token",
            &json!({
                "token_id": token_id.to_string(),
            }).to_string().into_bytes(),
        ).unwrap_json();
    nft_token
}

pub fn nft_transfer_call(
    nft_contract: &UserAccount,
    signer: &UserAccount,
    receiver: &UserAccount,
    token_id: &str,
    approval_id: Option<u64>,
    memo: Option<String>,
    msg: &str,
) -> ExecutionResult {
    signer.call(
        nft_contract.account_id(),
        "nft_transfer_call",
        &json!({
            "receiver_id": receiver.account_id(),
            "token_id": token_id.to_string(),
            "approval_id": approval_id,
            "memo" : memo,
            "msg" : msg.to_string()
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        1
    )
}

pub fn ft_transfer(
    ft_contract: &UserAccount,
    signer: &UserAccount,
    receiver: &UserAccount,
    amount: U128,
    memo: Option<String>
) -> ExecutionResult {
    signer.call(
        ft_contract.account_id(),
        "ft_transfer",
        &json!({
            "receiver_id": receiver.account_id(),
            "amount": amount,
            "memo": memo
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        1
    )
}

pub fn ft_transfer_call(
    ft_contract: &UserAccount,
    signer: &UserAccount,
    receiver: &UserAccount,
    amount: U128,
    memo: Option<String>,
    msg: String,
) -> ExecutionResult {
    signer.call(
        ft_contract.account_id(),
        "ft_transfer_call",
        &json!({
            "receiver_id": receiver.account_id(),
            "amount": amount,
            "memo" : memo,
            "msg" : msg
        }).to_string().into_bytes(),
        DEFAULT_GAS,
        1
    )
}

pub fn ft_transfer_call_asac(
    asac_ft_contract: &UserAccount,
    signer: &UserAccount,
    receiver: &UserAccount,
    token_id: &str, 
    action: Option<&str>,
    tuition_fee: u128,
) -> ExecutionResult {
    let action = action.unwrap_or("pay_tuition").to_string();
    let school_args = SchoolArgs {
        action: action,
        token_id : Some(token_id.to_string())
    };
    let school_args_json = serde_json::to_string(&school_args).unwrap();
    ft_transfer_call(&asac_ft_contract, &signer, &receiver, U128(tuition_fee), None, school_args_json)
}

pub fn ft_storage_deposit(
    ft_contract: &UserAccount,
    signer: &UserAccount,
    deposit_account: &UserAccount,
) -> ExecutionResult {
    signer.call(
        ft_contract.account_id(), 
        "storage_deposit", 
        &json!({
            "account_id": deposit_account.account_id()
        }).to_string().as_bytes(), 
        DEFAULT_GAS, 
        to_yocto("0.1")
    )
}
pub fn ft_balance_of(
    ft_contract: &UserAccount,
    account: &UserAccount
) -> U128 {
    let ft_balance : U128 = ft_contract
        .view(
            ft_contract.account_id(),
            "ft_balance_of",
            &json!({
                "account_id": account.account_id()
            }).to_string().as_bytes()
        ).unwrap_json();
    ft_balance
}

// Runtime

pub fn nft_token_runtime(
    root_runtime: &RefMut<RuntimeStandalone>,
    nft_contract: &UserAccount,
    token_id: &str,
)-> Token {
    let nft_token : Token = root_runtime.view_method_call(
        &nft_contract.account_id().as_str(), 
        "nft_token", 
        &json!({
            "token_id": token_id.to_string()
        }).to_string().as_bytes().to_vec()
    ).unwrap_json();

    nft_token
}