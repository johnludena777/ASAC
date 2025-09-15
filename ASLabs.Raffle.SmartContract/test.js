const nearAPI = require("near-api-js"); // imports near api js

const { KeyPair, keyStores, connect, utils } = nearAPI;
const { parseNearAmount, formatNearAmount } = nearAPI.utils.format;
var fs = require('fs');

const homedir = require("os").homedir();
const CREDENTIALS_DIR = ".near-credentials";
const credentialsPath = require("path").join(homedir, CREDENTIALS_DIR);
const keyStore = new keyStores.UnencryptedFileSystemKeyStore(credentialsPath);
const config = {
    networkId: "testnet",
    keyStore, // optional if not signing transactions
    nodeUrl: "https://rpc.testnet.near.org",
    walletUrl: "https://wallet.testnet.near.org",
    helperUrl: "https://helper.testnet.near.org",
    explorerUrl: "https://explorer.testnet.near.org",
};

const GAS_FOR_NFT_APPROVE = "20000000000000";
const GAS_FOR_RESOLVE_TRANSFER = "10000000000000";
const MAX_GAS = "300000000000000";
const DEPOSIT = "450000000000000000000";
const DEPOSIT_NFT_TRANSFER = "540000000000000000000"

const logColor = {
    Reset: "\x1b[0m",
    Bright: "\x1b[1m",
    Dim: "\x1b[2m",
    Underscore: "\x1b[4m",
    Blink: "\x1b[5m",
    Reverse: "\x1b[7m",
    Hidden: "\x1b[8m",

    FgBlack: "\x1b[30m",
    FgRed: "\x1b[31m",
    FgGreen: "\x1b[32m",
    FgYellow: "\x1b[33m",
    FgBlue: "\x1b[34m",
    FgMagenta: "\x1b[35m",
    FgCyan: "\x1b[36m",
    FgWhite: "\x1b[37m",

    BgBlack: "\x1b[40m",
    BgRed: "\x1b[41m",
    BgGreen: "\x1b[42m",
    BgYellow: "\x1b[43m",
    BgBlue: "\x1b[44m",
    BgMagenta: "\x1b[45m",
    BgCyan: "\x1b[46m",
    BgWhite: "\x1b[47m",
}

var mainAccountName = fs.readFileSync('./neardev/dev-account', 'utf8');
var ftContract = fs.readFileSync('./out/ft.wasm');
var nftContract = fs.readFileSync('./out/nft.wasm');

let near;
let mainAccount;
let ft1Account;
let ft2Account;
let nft1Account;
let nft2Account;
let aliceAccount;
let bobAccount;
let charlieAccount;

jest.setTimeout("400000");

var oldConsoleLog = null;
var oldConsoleWarn = null;

const enableLogger = () => {
    if (oldConsoleLog == null)
        return;
    console.log = oldConsoleLog;
    console.warn = oldConsoleWarn;
}

const disableLogger = () => {
    oldConsoleLog = console.log;
    console.log = () => { };
    oldConsoleWarn = console.warn;
    console.warn = () => { };
};

const wait = async (sec) => {
    return new Promise((resolve) => {
        setTimeout(() => resolve(true), sec * 1000)
    })
}

const createAccount = async (accountName) => {
    let keyPair = KeyPair.fromRandom("ed25519");
    let publicKey = keyPair.publicKey.toString();
    await keyStore.setKey("testnet", accountName, keyPair);

    console.log(logColor.FgBlue, `Creating ${accountName} Account...`);
    await mainAccount.createAccount(
        accountName, // new account name
        publicKey, // public key for new account
        parseNearAmount("25.0") // initial balance for new account in yoctoNEAR
    );
}

const InitAccounts = async () => {
    await createAccount("ft1." + mainAccountName);
    ft1Account = await near.account("ft1." + mainAccountName)
    await createAccount("ft2." + mainAccountName);
    ft2Account = await near.account("ft2." + mainAccountName)
    await createAccount("nft1." + mainAccountName);
    nft1Account = await near.account("nft1." + mainAccountName)
    await createAccount("nft2." + mainAccountName);
    nft2Account = await near.account("nft2." + mainAccountName)
    await createAccount("alice." + mainAccountName);
    aliceAccount = await near.account("alice." + mainAccountName)
    await createAccount("bob." + mainAccountName);
    bobAccount = await near.account("bob." + mainAccountName)
    await createAccount("charlie." + mainAccountName);
    charlieAccount = await near.account("charlie." + mainAccountName)
}

const InitContracts = async () => {
    console.log(logColor.FgGreen, "Deploying Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "new",
        args: { owner_id: mainAccount.accountId },
        gas: MAX_GAS
    });
    enableLogger();

    console.log(logColor.FgGreen, "Deploying FT1 Contract...");
    disableLogger();
    await ft1Account.deployContract(ftContract);
    await ft1Account.functionCall({
        contractId: ft1Account.accountId, methodName: "new",
        args: { owner_id: ft1Account.accountId, total_supply: parseNearAmount("100000"), metadata: { spec: "ft-1.0.0", name: "Token1", symbol: "Token1", decimals: 24 } },
        gas: MAX_GAS
    });
    enableLogger();

    console.log(logColor.FgGreen, "Deploying FT2 Contract...");
    disableLogger();
    await ft2Account.deployContract(ftContract);
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "new",
        args: { owner_id: ft2Account.accountId, total_supply: parseNearAmount("100000"), metadata: { spec: "ft-1.0.0", name: "Token2", symbol: "Token2", decimals: 24 } },
        gas: MAX_GAS
    });
    enableLogger();

    console.log(logColor.FgGreen, "Deploying NFT1 Contract...");
    disableLogger();
    await nft1Account.deployContract(nftContract);
    await nft1Account.functionCall({
        contractId: nft1Account.accountId,
        methodName: "new_default_meta",
        args: { owner_id: nft1Account.accountId },
        gas: MAX_GAS
    });
    enableLogger();

    console.log(logColor.FgGreen, "Deploying NFT2 Contract...");
    disableLogger();
    await nft2Account.deployContract(nftContract);
    await nft2Account.functionCall({
        contractId: nft2Account.accountId,
        methodName: "new_default_meta",
        args: { owner_id: nft2Account.accountId },
        gas: MAX_GAS
    });
    enableLogger();

    console.log(logColor.FgGreen, "Initializing Raffle Contract's FT1 Account...(Charging 100 Token)");
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: mainAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: mainAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Alice's FT1 Account...(Charging 100 Token)");
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: aliceAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: aliceAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Bob's FT1 Account...(Charging 100 Token)");
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: bobAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: bobAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Raffle Contract's FT1 Account...(Charging 100 Token)");
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: charlieAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft1Account.functionCall({
        contractId: ft1Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: charlieAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Charlie's FT2 Account...(Charging 100 Token)");
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: mainAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: mainAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Alice's FT2 Account...(Charging 100 Token)");
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: aliceAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: aliceAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Bob's FT2 Account...(Charging 100 Token)");
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: bobAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: bobAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Initializing Charlie's FT2 Account...(Charging 100 Token)");
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "storage_deposit",
        args: { account_id: charlieAccount.accountId },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.00125")
    });
    enableLogger();
    disableLogger();
    await ft2Account.functionCall({
        contractId: ft2Account.accountId,
        methodName: "ft_transfer",
        args: { receiver_id: charlieAccount.accountId, amount: parseNearAmount("100") },
        gas: MAX_GAS,
        attachedDeposit: "1"
    });
    enableLogger();
    console.log(logColor.FgGreen, "Alice is minting '0' in the NFT1 Contract...");
    disableLogger();
    await nft1Account.functionCall({
        contractId: nft1Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "0", receiver_id: aliceAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Alice is minting '1' in the NFT1 Contract...");
    disableLogger();
    await nft1Account.functionCall({
        contractId: nft1Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "1", receiver_id: aliceAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Bob is minting '2' in the NFT1 Contract...");
    disableLogger();
    await nft1Account.functionCall({
        contractId: nft1Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "2", receiver_id: bobAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Charlie is minting '2' in the NFT1 Contract...");
    disableLogger();
    await nft1Account.functionCall({
        contractId: nft1Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "3", receiver_id: charlieAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Alice is minting '0' in the NFT2 Contract...");
    disableLogger();
    await nft2Account.functionCall({
        contractId: nft2Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "0", receiver_id: aliceAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Alice is minting '1' in the NFT2 Contract...");
    disableLogger();
    await nft2Account.functionCall({
        contractId: nft2Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "1", receiver_id: aliceAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Bob is minting '1' in the NFT2 Contract...");
    disableLogger();
    await nft2Account.functionCall({
        contractId: nft2Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "2", receiver_id: bobAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();
    console.log(logColor.FgGreen, "Charlie is minting '2' in the NFT2 Contract...");
    disableLogger();
    await nft2Account.functionCall({
        contractId: nft2Account.accountId,
        methodName: "nft_mint",
        args: { token_id: "3", receiver_id: charlieAccount.accountId, token_metadata: { title: "Olympus Mons", description: "Tallest mountain in charted solar system", media: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/00/Olympus_Mons_alt.jpg/1024px-Olympus_Mons_alt.jpg", copies: 1 } },
        gas: MAX_GAS,
        attachedDeposit: parseNearAmount("0.1")
    });
    enableLogger();

    let royalty_data = {};
    royalty_data[ft1Account.accountId] = 4000;
    royalty_data[ft2Account.accountId] = 6000;
    console.log(logColor.FgGreen, "Register NFT1 Collection as Verified in the Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "append_nft_contract_id",
        args: { nft_contract_id: nft1Account.accountId },
        gas: MAX_GAS
    });
    enableLogger();
    console.log(logColor.FgGreen, "Register NFT2 Collection as Verified in the Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "append_nft_contract_id",
        args: { nft_contract_id: nft2Account.accountId },
        gas: MAX_GAS
    });
    enableLogger();
    console.log(logColor.FgGreen, "Set Raffle Creation Fee as 0.1Near in the Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "set_raffle_creation_fee",
        args: { raffle_creation_fee: parseNearAmount("0.1") },
        gas: MAX_GAS
    });
    enableLogger();
    console.log(logColor.FgGreen, "Register Royalty Accounts in the Raffle Contract(FT1: 40%, FT2: 60%)...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "set_royalty_for_accounts",
        args: { royalty_data: royalty_data },
        gas: MAX_GAS
    });
    enableLogger();
    console.log(logColor.FgGreen, "Register 3% as Royalty for FT1 Token Raffles in the Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "insert_royalty_rate_per_token",
        args: { account_id: ft1Account.accountId, royalty: 300 },
        gas: MAX_GAS
    });
    enableLogger();
    console.log(logColor.FgGreen, "Register 4% as Royalty for Near Token Raffles in the Raffle Contract...");
    disableLogger();
    await mainAccount.functionCall({
        contractId: mainAccount.accountId,
        methodName: "insert_royalty_rate_per_token",
        args: { account_id: "near", royalty: 400 },
        gas: MAX_GAS
    });
    enableLogger();
}

const Init = async () => {
    await InitAccounts();
    await InitContracts();
};


describe("Initializing Test", () => {

    beforeAll(async () => {
        near = await connect(config);
        mainAccount = await near.account(mainAccountName);
        await Init();
    });

    test("Case 1: Testing Raffle with Near", async () => {

        let result;
        let attachDeposit = 0n;
        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_initial_storage_cost",
            {
            }
        );
        console.log(`Case 1: Initial Storage Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_raffle_creation_fee",
            {
            }
        );
        console.log(`Case 1: Raffle Creation Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_ticket_storage_cost",
            {
            }
        );
        console.log(`Case 1: Ticket Storage Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result) * 200n;

        let now = Date.now();
        let end_time = now * 1000000 + 50000000000;

        console.log(logColor.FgBlue, "Case 1[Action]: Set Raffle End time to 50 secs later and Creating Raffle with '0' of NFT 1 Collection in Near option.")

        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: mainAccount.accountId,
            methodName: "create_raffle",
            args: {
                nft_contract_id: nft1Account.accountId,
                token_id: "0",
                end_time: end_time,
                ft_contract_id: "near",
                price: parseNearAmount("0.01"),
                ticket_supply: 200
            },
            gas: MAX_GAS,
            attachedDeposit: attachDeposit.toString()
        });
        enableLogger();
        console.log(logColor.FgGreen, "Case 1[Outcome]: Raffle Creation Succeed");

        let raffle_index = parseInt(Buffer.from(result.status.SuccessValue, 'base64').toString());

        let errMsg = '';

        console.log(logColor.FgYellow, "Case 1[Action]: Bob send 1 Near to buy 100 Tickets");

        disableLogger();
        try {
            result = await bobAccount.functionCall({
                contractId: mainAccount.accountId,
                methodName: "enter",
                args: {
                    raffle_index: raffle_index,
                    num: 100
                },
                gas: MAX_GAS,
                attachedDeposit: parseNearAmount("1")
            });
        } catch (err) {
            errMsg = err.kind.ExecutionError;
        }
        enableLogger();
        expect(errMsg).toMatch(/(Raffle is not activated yet)/);

        console.log(logColor.FgRed, "Case 1[Outcome]: Ticket Purchase Failed cause the raffle is not activated yet");

        console.log(logColor.FgYellow, "Case 1[Action]: Bob send '2' of NFT 1 Collection to activate Raffle.")
        disableLogger();
        result = await bobAccount.functionCall({
            contractId: nft1Account.accountId,
            methodName: "nft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                token_id: "2",
                msg: JSON.stringify({ raffle_index: raffle_index })
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();
        expect(Buffer.from(result.status.SuccessValue, 'base64').toString()).toEqual('false');
        console.log(logColor.FgRed, "Case 1[Outcome]: Activation Failed cause raffle created with '0' of NFT 1 Collection");

        console.log(logColor.FgBlue, "Case 1[Action]: Alice send '0' of NFT 1 Collection to activate Raffle.")
        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: nft1Account.accountId,
            methodName: "nft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                token_id: "0",
                msg: JSON.stringify({ raffle_index: raffle_index })
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();
        expect(Buffer.from(result.status.SuccessValue, 'base64').toString()).toEqual('true');

        let raffle_activated = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_active",
            {
                raffle_index: raffle_index
            }
        );
        expect(raffle_activated).toEqual(true);

        console.log(logColor.FgGreen, "Case 1[Outcome]: Raffle Activation Succeed");

        console.log(logColor.FgYellow, "Case 1[Action]: Bob send 0.1 Near to buy 100 Tickets")

        disableLogger();
        try {
            result = await bobAccount.functionCall({
                contractId: mainAccount.accountId,
                methodName: "enter",
                args: {
                    raffle_index: raffle_index,
                    num: 100
                },
                gas: MAX_GAS,
                attachedDeposit: parseNearAmount("0.1")
            });
        } catch (err) {
            errMsg = err.kind.ExecutionError;
        }
        enableLogger();
        expect(errMsg).toMatch(/(Smart contract panicked: 100 raffle tickets costs 1000000000000000000000000)/);

        console.log(logColor.FgRed, "Case 1[Outcome]: Ticket Purchase Failed cause he sent 0.1 Near and Ticket price is 0.01 Near.")

        console.log(logColor.FgBlue, "Case 1[Action]: Bob send 10 Near to buy 100 Tickets")

        let baseBalance = await bobAccount.getAccountBalance();
        disableLogger();
        result = await bobAccount.functionCall({
            contractId: mainAccount.accountId,
            methodName: "enter",
            args: {
                raffle_index: raffle_index,
                num: 100
            },
            gas: MAX_GAS,
            attachedDeposit: parseNearAmount("10")
        });
        enableLogger();

        let changeBalance = await bobAccount.getAccountBalance();

        expect(BigInt(changeBalance.available)).toBeGreaterThan(BigInt(baseBalance.available) - 1010000000000000000000000n);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_entries",
            {
                raffle_index: raffle_index
            }
        );
        expect(result.length).toEqual(100);

        console.log(logColor.FgGreen, "Case 1[Outcome]: Ticket Purchase Succeed and now he have 100 tickets and get 9 Near Back");

        await wait(20);

        console.log(logColor.FgYellow, "Case 1[Action]: Bob send 1 Near to buy 100 Tickets");

        disableLogger();
        try {
            result = await bobAccount.functionCall({
                contractId: mainAccount.accountId,
                methodName: "enter",
                args: {
                    raffle_index: raffle_index,
                    num: 100
                },
                gas: MAX_GAS,
                attachedDeposit: parseNearAmount("1")
            });
        } catch (err) {
            errMsg = err.kind.ExecutionError;
        }
        enableLogger();
        expect(errMsg).toMatch(/(Raffle has ended)/);

        console.log(logColor.FgRed, "Case 1[Outcome]: Ticket Purchase Failed cause the raffle ended");

        console.log(logColor.FgYellow, "Case 1[Action]: Bob trying to resolve the raffle.")

        disableLogger();
        try {
            result = await bobAccount.functionCall({
                contractId: mainAccount.accountId,
                methodName: "resolve",
                args: {
                    raffle_index: raffle_index
                },
                gas: MAX_GAS,
            });
        } catch (err) {
            errMsg = err.kind.ExecutionError;
        }
        enableLogger();
        expect(errMsg).toMatch(/(Only the owner or creator is allowed to invoke this method)/);

        console.log(logColor.FgRed, "Case 1[Outcome]: Raffle Resolution failed cause bob is neither Contract Owner nor Raffle Creator.")

        console.log(logColor.FgBlue, "Case 1[Action]: Alice trying to resolve the raffle.")

        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: mainAccount.accountId,
            methodName: "resolve",
            args: {
                raffle_index: raffle_index
            },
            gas: MAX_GAS,
        });
        enableLogger();

        console.log(logColor.FgGreen, "Case 1[Outcome]: Raffle Resolution succeed.")
    })

    test("Case 2: Testing Raffle with FT", async () => {

        let result;
        let attachDeposit = 0n;
        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_initial_storage_cost",
            {
            }
        );
        // console.log(`Case 1: Initial Storage Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_raffle_creation_fee",
            {
            }
        );
        // console.log(`Case 1: Raffle Creation Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_ticket_storage_cost",
            {
            }
        );
        // console.log(`Case 1: Ticket Storage Cost is ${result}.`);
        attachDeposit = attachDeposit + BigInt(result) * 200n;

        let now = Date.now();
        let end_time = now * 1000000 + 50000000000;

        console.log(logColor.FgBlue, "Case 2[Action]: Set Raffle End time to 50 secs later and Creating Raffle with '0' of NFT 2 Collection in FT1 option.")

        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: mainAccount.accountId,
            methodName: "create_raffle",
            args: {
                nft_contract_id: nft2Account.accountId,
                token_id: "0",
                end_time: end_time,
                ft_contract_id: ft1Account.accountId,
                price: parseNearAmount("0.01"),
                ticket_supply: 200
            },
            gas: MAX_GAS,
            attachedDeposit: attachDeposit.toString()
        });
        enableLogger();
        console.log(logColor.FgGreen, "Case 2[Outcome]: Raffle Creation Succeed");

        let raffle_index = parseInt(Buffer.from(result.status.SuccessValue, 'base64').toString());

        let errMsg = '';

        console.log(logColor.FgYellow, "Case 2[Action]: Bob send 1 FT1 to buy 100 Tickets");

        disableLogger();
        result = await bobAccount.functionCall({
            contractId: ft1Account.accountId,
            methodName: "ft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                amount: parseNearAmount("1"),
                msg: JSON.stringify({ raffle_index: raffle_index, num: 100 }),
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        errMsg = result.receipts_outcome[1].outcome.status.Failure.ActionError.kind.FunctionCallError.ExecutionError;
        enableLogger();
        expect(errMsg).toMatch(/(Raffle is not activated yet)/);

        console.log(logColor.FgRed, "Case 2[Outcome]: Ticket Purchase Failed cause the raffle is not activated yet");

        console.log(logColor.FgYellow, "Case 2[Action]: Bob send '2' of NFT 2 Collection to activate Raffle.")
        disableLogger();
        result = await bobAccount.functionCall({
            contractId: nft2Account.accountId,
            methodName: "nft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                token_id: "2",
                msg: JSON.stringify({ raffle_index: raffle_index })
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();
        expect(Buffer.from(result.status.SuccessValue, 'base64').toString()).toEqual('false');
        console.log(logColor.FgRed, "Case 2[Outcome]: Activation Failed cause raffle created with '0' of NFT 2 Collection");

        console.log(logColor.FgBlue, "Case 2[Action]: Alice send '0' of NFT 2 Collection to activate Raffle.")
        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: nft2Account.accountId,
            methodName: "nft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                token_id: "0",
                msg: JSON.stringify({ raffle_index: raffle_index })
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();
        expect(Buffer.from(result.status.SuccessValue, 'base64').toString()).toEqual('true');

        let raffle_activated = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_active",
            {
                raffle_index: raffle_index
            }
        );
        expect(raffle_activated).toEqual(true);

        console.log(logColor.FgGreen, "Case 2[Outcome]: Raffle Activation Succeed");

        console.log(logColor.FgYellow, "Case 2[Action]: Bob send 0.1 FT1 to buy 100 Tickets")

        disableLogger();
        result = await bobAccount.functionCall({
            contractId: ft1Account.accountId,
            methodName: "ft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                amount: parseNearAmount("0.1"),
                msg: JSON.stringify({ raffle_index: raffle_index, num: 100 }),
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();
        errMsg = result.receipts_outcome[1].outcome.status.Failure.ActionError.kind.FunctionCallError.ExecutionError;
        expect(errMsg).toMatch(/(Smart contract panicked: 100 raffle tickets costs 1000000000000000000000000)/);

        console.log(logColor.FgRed, "Case 2[Outcome]: Ticket Purchase Failed cause he sent 0.1 Near and Ticket price is 0.01 Near.")

        console.log(logColor.FgBlue, "Case 2[Action]: Bob send 10 Near to buy 100 Tickets")

        let baseBalance = await bobAccount.viewFunction(
            ft1Account.accountId,
            "ft_balance_of",
            {
                account_id: bobAccount.accountId
            }
        );
        disableLogger();
        result = await bobAccount.functionCall({
            contractId: ft1Account.accountId,
            methodName: "ft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                amount: parseNearAmount("10"),
                msg: JSON.stringify({ raffle_index: raffle_index, num: 100 }),
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        enableLogger();

        let changeBalance = await bobAccount.viewFunction(
            ft1Account.accountId,
            "ft_balance_of",
            {
                account_id: bobAccount.accountId
            }
        );

        expect(BigInt(changeBalance)).toEqual(BigInt(baseBalance) - 1000000000000000000000000n);

        result = await aliceAccount.viewFunction(
            mainAccount.accountId,
            "get_entries",
            {
                raffle_index: raffle_index
            }
        );
        expect(result.length).toEqual(100);

        console.log(logColor.FgGreen, "Case 2[Outcome]: Ticket Purchase Succeed and now he have 100 tickets and get 9 FT1 Back");

        await wait(20);

        console.log(logColor.FgYellow, "Case 2[Action]: Bob send 1 FT1 to buy 100 Tickets");

        disableLogger();
        result = await bobAccount.functionCall({
            contractId: ft1Account.accountId,
            methodName: "ft_transfer_call",
            args: {
                receiver_id: mainAccount.accountId,
                amount: parseNearAmount("1"),
                msg: JSON.stringify({ raffle_index: raffle_index, num: 100 }),
            },
            gas: MAX_GAS,
            attachedDeposit: "1"
        });
        errMsg = result.receipts_outcome[1].outcome.status.Failure.ActionError.kind.FunctionCallError.ExecutionError;
        enableLogger();
        expect(errMsg).toMatch(/(Raffle has ended)/);

        console.log(logColor.FgRed, "Case 2[Outcome]: Ticket Purchase Failed cause the raffle ended");

        console.log(logColor.FgYellow, "Case 2[Action]: Bob trying to resolve the raffle.")

        disableLogger();
        try {
            result = await bobAccount.functionCall({
                contractId: mainAccount.accountId,
                methodName: "resolve",
                args: {
                    raffle_index: raffle_index
                },
                gas: MAX_GAS,
            });
        } catch (err) {
            errMsg = err.kind.ExecutionError;
        }
        enableLogger();
        expect(errMsg).toMatch(/(Only the owner or creator is allowed to invoke this method)/);

        console.log(logColor.FgRed, "Case 2[Outcome]: Raffle Resolution failed cause bob is neither Contract Owner nor Raffle Creator.")

        console.log(logColor.FgBlue, "Case 2[Action]: Alice trying to resolve the raffle.")

        disableLogger();
        result = await aliceAccount.functionCall({
            contractId: mainAccount.accountId,
            methodName: "resolve",
            args: {
                raffle_index: raffle_index
            },
            gas: MAX_GAS,
        });
        enableLogger();

        console.log(logColor.FgGreen, "Case 2[Outcome]: Raffle Resolution succeed.")
    })
});