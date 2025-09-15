- Unet Test on Near SDK
    o default()
        Failed.
        Contract not initialized and panicked.
    o new()
        Succeed.
        Contract is Initialized. 
    o append_nft_contract_id() - with user account
        Failed.
        It is owner's method and panicked.
    o append_nft_contracT_id(), remove_nft_contract_id(), get_nft_contract_id() - with owner account
        Succeed.
        Added 2 addesses and it was successfully added and removed 1 and also it was successfully removed.
    o set_royalty_for_accounts() - sum of royalties is not 10000
        Failed
        The sum of royalies should be 10000.
    o set_royalty_for_accounts(), get_royalty_for_accounts() - sum of royalties is 10000
        Succeed
        The royalty for accounts set correctly.
    o set_raffle_creation_fee(), get_raffle_creation_fee() - with owner account
        Succeed.
        The creation fee set correctly.
    o insert_royalty_rate_per_token(), remove_royalty_rate_per_token(), get_royalty_rate_per_tokens() - with owner account
        Succeed.
        The royalties per tokens set correctly.
    o set_minimum_ticket_supply(), get_minimum_ticket_supply() - with owner account
        Succeed.
        The minimum ticket supply set correctly.
    o set_minimum_duration(), get_minimum_duration() - with owner account
        Succeed.
        The minimum duration set correctly.
    o create_raffle()
        Input - nft_contract_id: "test1.testnet",
                token_id: "0",
                end_time: now + 3700(s)
                ft_contract_id: "test2.testnet",
                price: 1.0,
                total_supply: 200,
        Result - Succeed.
                Raffle created successfully and when get specific with get functions they were correct.
    o create_raffle()
        Input - Incorrect nft_contract_id
        Result - Failed with "nft_contract_id is not allowed!"
    o create_raffle()
        Input - Incorrect total_supply
        Result - Failed with "Ticket Supply should be set to at least 100."
    o create_raffle()
        Input - Incorrect ft_contract_id
        Result - Failed with "ft_contract_id is not allowed!"
    o create_raffle()
        Input - Incorrect end_time
        Result - Failed with "end_time does not meet the minimum raffle duration condition!"
    o create_raffle()
        Input - Incorrect deposit
        Result - Failed with "Must deposit exactly 144870000035000000000000 NEAR."
    o enter()
        Input - raffle_index: 0,
                num_to_buy: 10,
                deposit: 10 Near,
        Result - Failed with "Raffle is not activated yet"
- Manual Test on Node.js Jest Module
    There are 2 Cases and one is with Near Token option and the other one is with FT1 Token option.

    o Before Testing, there is Accounts Creation and Contract Deploying and Initializing process.

        Creating ft1.dev-1657539802855-31670105941120 Account...
        Creating ft2.dev-1657539802855-31670105941120 Account...
        Creating nft1.dev-1657539802855-31670105941120 Account...
        Creating nft2.dev-1657539802855-31670105941120 Account...
        Creating alice.dev-1657539802855-31670105941120 Account...
        Creating bob.dev-1657539802855-31670105941120 Account...
        Creating charlie.dev-1657539802855-31670105941120 Account...
        Deploying Raffle Contract...
        Deploying FT1 Contract...
        Deploying FT2 Contract...
        Deploying NFT1 Contract...
        Deploying NFT2 Contract...
        Initializing Raffle Contract's FT1 Account...(Charging 100 Token)
        Initializing Alice's FT1 Account...(Charging 100 Token)
        Initializing Bob's FT1 Account...(Charging 100 Token)
        Initializing Raffle Contract's FT1 Account...(Charging 100 Token)
        Initializing Charlie's FT2 Account...(Charging 100 Token)
        Initializing Alice's FT2 Account...(Charging 100 Token)
        Initializing Bob's FT2 Account...(Charging 100 Token)
        Initializing Charlie's FT2 Account...(Charging 100 Token)
        Alice is minting '0' in the NFT1 Contract...
        Alice is minting '1' in the NFT1 Contract...
        Bob is minting '2' in the NFT1 Contract...
        Charlie is minting '2' in the NFT1 Contract...
        Alice is minting '0' in the NFT2 Contract...
        Alice is minting '1' in the NFT2 Contract...
        Bob is minting '1' in the NFT2 Contract...
        Charlie is minting '2' in the NFT2 Contract...
        Register NFT1 Collection as Verified in the Raffle Contract...
        Register NFT2 Collection as Verified in the Raffle Contract...
        Set Raffle Creation Fee as 0.1Near in the Raffle Contract...
        Register Royalty Accounts in the Raffle Contract(FT1: 40%, FT2: 60%)...
        Register 3% as Royalty for FT1 Token Raffles in the Raffle Contract...
        Register 4% as Royalty for Near Token Raffles in the Raffle Contract...
    o Near Token case Test.
        Case 1: Initial Storage Cost is 4770000035000000000000.
        Case 1: Raffle Creation Cost is 100000000000000000000000.
        Case 1: Ticket Storage Cost is 700000000000000000000.
        Case 1[Action]: Set Raffle End time to 50 secs later and Creating Raffle with '0' of NFT 1 Collection in Near option.
        Case 1[Outcome]: Raffle Creation Succeed
        Case 1[Action]: Bob send 1 Near to buy 100 Tickets
        Case 1[Outcome]: Ticket Purchase Failed cause the raffle is not activated yet
        Case 1[Action]: Bob send '2' of NFT 1 Collection to activate Raffle.
        Case 1[Outcome]: Activation Failed cause raffle created with '0' of NFT 1 Collection
        Case 1[Action]: Alice send '0' of NFT 1 Collection to activate Raffle.
        Case 1[Outcome]: Raffle Activation Succeed
        Case 1[Action]: Bob send 0.1 Near to buy 100 Tickets
        Case 1[Outcome]: Ticket Purchase Failed cause he sent 0.1 Near and Ticket price is 0.01 Near.
        Case 1[Action]: Bob send 10 Near to buy 100 Tickets
        Case 1[Outcome]: Ticket Purchase Succeed and now he have 100 tickets and get 9 Near Back
        Case 1[Action]: Bob send 1 Near to buy 100 Tickets
        Case 1[Outcome]: Ticket Purchase Failed cause the raffle ended
        Case 1[Action]: Bob trying to resolve the raffle.
        Case 1[Outcome]: Raffle Resolution failed cause bob is neither Contract Owner nor Raffle Creator.
        Case 1[Action]: Alice trying to resolve the raffle.
        Case 1[Outcome]: Raffle Resolution succeed.
    o FT1 Token case Test.
        Case 2[Action]: Set Raffle End time to 50 secs later and Creating Raffle with '0' of NFT 2 Collection in FT1 option.
        Case 2[Outcome]: Raffle Creation Succeed
        Case 2[Action]: Bob send 1 FT1 to buy 100 Tickets
        Case 2[Outcome]: Ticket Purchase Failed cause the raffle is not activated yet
        Case 2[Action]: Bob send '2' of NFT 2 Collection to activate Raffle.
        Case 2[Outcome]: Activation Failed cause raffle created with '0' of NFT 2 Collection
        Case 2[Action]: Alice send '0' of NFT 2 Collection to activate Raffle.
        Case 2[Outcome]: Raffle Activation Succeed
        Case 2[Action]: Bob send 0.1 FT1 to buy 100 Tickets
        Case 2[Outcome]: Ticket Purchase Failed cause he sent 0.1 Near and Ticket price is 0.01 Near.
        Case 2[Action]: Bob send 10 Near to buy 100 Tickets
        Case 2[Outcome]: Ticket Purchase Succeed and now he have 100 tickets and get 9 FT1 Back
        Case 2[Action]: Bob send 1 FT1 to buy 100 Tickets
        Case 2[Outcome]: Ticket Purchase Failed cause the raffle ended
        Case 2[Action]: Bob trying to resolve the raffle.
        Case 2[Outcome]: Raffle Resolution failed cause bob is neither Contract Owner nor Raffle Creator.
        Case 2[Action]: Alice trying to resolve the raffle.
        Case 2[Outcome]: Raffle Resolution succeed.

    o Final Result.
        PASS  ./test.js (342.682 s)
        Initializing Test
            ✓ Case 1: Testing Raffle with Near (67980 ms)
            ✓ Case 2: Testing Raffle with FT (80401 ms)

        Test Suites: 1 passed, 1 total
        Tests:       2 passed, 2 total
        Snapshots:   0 total
        Time:        342.801 s, estimated 364 s
        Ran all test suites matching /test.js/i.
