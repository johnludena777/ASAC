near create-account asac_raffle_4.xuguangxia.testnet --masterAccount xuguangxia.testnet --initialBalance 5

near deploy --accountId asac_raffle_4.xuguangxia.testnet --wasmFile out/raffle.wasm --initFunction new --initArgs '{"owner_id": "xuguangxia.testnet"}' --initGas '300000000000000'
