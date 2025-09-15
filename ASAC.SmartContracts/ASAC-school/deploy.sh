#!/bin/bash
export file=../out/asac_school.wasm

near dev-deploy --wasmFile $file --initFunction init --initArgs '{"owner_id": "asac.aslabs.testnet", "ft_contract_id": "coin.asac.aslabs.testnet", "nft_contract_id": "nft.asac.aslabs.testnet", "locking_days": 30, "tuition_fee": "100000000000"}'

read -p "Press any key to continue..."