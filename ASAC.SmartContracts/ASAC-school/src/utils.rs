use crate::*;

pub const ONE_DAY_IN_NANO: Timestamp = 86_400_000_000_000;

pub(crate) fn hash_account_id(account_id: &AccountId) -> CryptoHash {
    let mut hash = CryptoHash::default();
    // Hash account ID and return it self
    hash.copy_from_slice(&env::sha256(account_id.as_bytes()));

    hash
}

pub(crate) fn hash_token_id(token_id: &TokenId) -> CryptoHash {
    let mut hash = CryptoHash::default();
    // Hash token ID and return it self
    hash.copy_from_slice(&env::sha256(token_id.as_bytes()));

    hash
}

pub(crate) fn is_full(traits: &Traits) -> bool {
    traits.contains(&Trait::Speaking)
        && traits.contains(&Trait::Listening)
        && traits.contains(&Trait::Reading)
        && traits.contains(&Trait::Writing)
}

pub(crate) fn get_available_traits(traits: &Traits) -> Vec<Trait> {
    let mut missing_traits = vec![
        Trait::Speaking,
        Trait::Listening,
        Trait::Reading,
        Trait::Writing,
    ];
    let mut i: usize = 4;
    while i > 0 {
        if traits.contains(&missing_traits[i - 1]) {
            missing_traits.remove(i - 1);
        }
        i -= 1;
    }
    missing_traits
}

pub(crate) fn get_random_trait(traits: &Traits) -> Trait{
    if is_full(&traits) {
        panic!("ASAC: The token has full traits.")
    }
    let missing_traits = get_available_traits(&traits);
    let random_num = (get_random_number(0) as usize) % missing_traits.len();
    missing_traits[random_num].clone()
}

pub(crate) fn get_random_number(shift_amount: u32) -> u32 {
    let mut seed = env::random_seed();
    let seed_len = seed.len();
    let mut arr: [u8; 4] = Default::default();
    seed.rotate_left(shift_amount as usize % seed_len);
    arr.copy_from_slice(&seed[..4]);
    u32::from_le_bytes(arr)
}

impl SchoolContract {
    pub(crate) fn get_enrolled_tokens_by_account_or_default(
        &self,
        account_id: &AccountId,
    ) -> TokenIds {
        self.enrolled_tokens_by_account
            .get(account_id)
            .unwrap_or(TokenIds::new(
                StorageKey::EnrolledTokensByAccountInnerKey {
                    account_id_hash: hash_account_id(account_id),
                },
            ))
    }

    pub(crate) fn get_graduated_traits_or_default(
        &self,
        token_id: &TokenId,
    ) -> Traits {
        self.graduated_list
            .get(&token_id)
            .unwrap_or(UnorderedSet::new(StorageKey::GraduatedListInnerKey {
                token_id_hash: hash_token_id(&token_id),
            }))
    }

    pub(crate) fn assert_contract_owner(&self) {
        assert_eq!(
            self.owner_id,
            env::signer_account_id(),
            "ASAC: Only owner can execute this function."
        );
    }

    pub(crate) fn assert_enrolled_token(&self, account_id: &AccountId, token_id: &TokenId) {
        let own_token_ids = self
            .enrolled_tokens_by_account
            .get(&account_id)
            .expect("ASAC: The given account has no token.");
            
        assert!(
            own_token_ids.contains(token_id),
            "ASAC: The given token does not belong to given account."
        );
    }

    pub(crate) fn is_training_completed(
        &self,
        token_id: &TokenId,
    ) -> bool {
        let enrolled_data = self.enrolled_list.get(&token_id).expect("ASAC: Token not exist.");
        
        let unlock_at = enrolled_data
            .unlock_at
            .unwrap();
        
        unlock_at < env::block_timestamp()
    }
}
