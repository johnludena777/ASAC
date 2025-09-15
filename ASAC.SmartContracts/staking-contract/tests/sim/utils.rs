use near_sdk_sim::{deploy, init_simulator, to_yocto, UserAccount, ContractAccount};
use contract::StakeFarmContract;
use ft::FungibleContract;

// Load in contract bytes at runtime
near_sdk_sim::lazy_static_include::lazy_static_include_bytes! {
    CONTRACT_WASM_BYTES => "target/wasm32-unknown-unknown/release/contract.wasm",
    FUNGIBLE_TOKEN_WASM_BYTES => "target/wasm32-unknown-unknown/release/ft.wasm",
}

const STAKING_CONTRACT_ID: &str = "contract";
const FT_CONTRACT_ID: &str = "token_contract";

pub fn init() -> (UserAccount, ContractAccount<StakeFarmContract>, ContractAccount<FungibleContract>, UserAccount, UserAccount, UserAccount) {
    let root = init_simulator(None);

    let contract = deploy!(
        contract: StakeFarmContract,
        contract_id: STAKING_CONTRACT_ID,
        bytes: &CONTRACT_WASM_BYTES,
        signer_account: root
    );

    let ft_contract = deploy!(
        contract: FungibleContract,
        contract_id: FT_CONTRACT_ID,
        bytes: &FUNGIBLE_TOKEN_WASM_BYTES,
        signer_account: root
    );

    let team = root.create_user(
        "team".parse().unwrap(),
        to_yocto("100")
    );

    let user = root.create_user(
        "user".parse().unwrap(),
        to_yocto("100")
    );

    let nft_contract = root.create_user(
        "nft_contract".parse().unwrap(),
        to_yocto("100")
    );

    (root, contract, ft_contract, team, user, nft_contract)
}