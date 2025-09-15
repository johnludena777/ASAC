import React, { useContext, createContext, useEffect } from "react";
import {
  connect,
  Contract,
  keyStores,
  WalletConnection,
  utils,
} from "near-api-js";
import { Buffer } from "buffer";
import getConfig from "./config";
global.Buffer = Buffer;

const nearConfig = getConfig(
  process.env.REACT_APP_ENVIRONMENT || "development"
);

export const NearContext = createContext(null);

const FULL_GAS = "300000000000000";

// Initialize contract & set global variables
export async function initContract() {
  // Initialize connection to the NEAR testnet
  const near = await connect(
    Object.assign(
      { deps: { keyStore: new keyStores.BrowserLocalStorageKeyStore() } },
      nearConfig
    )
  );

  // Initializing Wallet based Account. It can work with NEAR testnet wallet that
  // is hosted at https://wallet.testnet.near.org
  const walletConnection = new WalletConnection(near, "aslabs");

  const raffleContract = await new Contract(
    walletConnection.account(),
    nearConfig.raffleContractName,
    {
      viewMethods: [
        "get_raffle_ids_by_creator_id",
        "get_num_raffles",
        "has_raffle",
        "get_num_tickets_sold",
        "get_nft_contract_id",
        "get_token_id",
        "get_active",
        "get_end_time",
        "get_claimed",
        "get_winner_id",
        "get_entries",
        "get_raffle",
        "get_raffles",
        "get_buyer_raffle_supply",
        "get_buyer_raffle_ids",
        "get_end_time",
        "get_end_time",
        "get_nft_contract_ids",
        "get_royalty_rate_per_tokens"
      ],
      changeMethods: ["create_raffle", "enter", "resolve"],
    }
  );

  // use a contract view method
  const nftContractIds = await contract.get_nft_contract_ids({
  });

  const royaltyRates = await contract.get_royalty_rate_per_tokens({
  });

  const ftContractIds = royaltyRates.keys()

  const [nftContractReady, setNftContractReady] = useState(false);
  const [ftContractReady, setFtContractReady] = useState(false);
  const [nftContracts, setNftContracts] = useState(new Map());
  const [ftContracts, setFtContracts] = useState(new Map());

  const initNFTContracts = async () => {
    let nftContractList = new Map();
    for (let i = 0; i < nftContractIds.length; i++) {
      const nftContract = await new Contract(
        walletConnection.account(),
        nftContractIds[i],
        {
          viewMethods: [
            "nft_token"
          ],
        }
      );
      nftContractList.set(nftContractIds[i], nftContract);
    }
    setNftContracts(nftContractList);
    setNftContractReady(true);
  }

  const initFTContracts = async () => {
    let ftContractList = new Map();
    for (let i = 0; i < ftContractIds.length; i++) {
      const ftContract = await new Contract(
        walletConnection.account(),
        ftContractIds[i],
        {
          viewMethods: [
            "ft_balance_of"
          ],
        }
      );
      ftContractList.set(ftContractIds[i], ftContract);
    }
    setFtContracts(ftContractList);
    setFtContractReady(true);
  }

  initNFTContracts();
  initFTContracts();

  return {
    near,
    config: nearConfig,
    walletConnection,
    raffleContract,
    nftContracts,
    ftContracts,
    nftContractReady,
    ftContractReady
  };
}

export function useNearLogin() {
  const context = useContext(NearContext);
  if (context === null) {
    throw new Error("useNear must be used within a NearProvider.");
  }
  const accountId = context.walletConnection.getAccountId();

  const signIn = () => {
    context.walletConnection.requestSignIn({
      contractId: nearConfig.schoolContractName,
    });
  };

  const signOut = () => {
    context.walletConnection.signOut();
    window.location.replace(window.location.href);
  };

  // context.walletConnection.getAccountId()
  return {
    isLoggedIn: !!accountId,
    accountId,
    signIn,
    signOut,
  };
}

export function useRaffle() {
  const context = useContext(NearContext);
  if (context === null) {
    throw new Error("useNear must be used within a NearProvider.");
  }

  const { raffleContract,
    nftContracts,
    ftContracts,
    nftContractReady,
    ftContractReady,
    walletConnection } = context;

  const account = walletConnection.account();
  const accountId = account.accountId;

  const assertLoggedIn = () => {
    if (!accountId) throw Error("Must be logged in");
  };

  const assertNFTContractReady = () => {
    if (!nftContractReady) throw Error("NFTContracts Must be loaded");
  };

  const assertFTContractReady = () => {
    if (!ftContractReady) throw Error("FTContracts Must be loaded");
  };

  // context.walletConnection.getAccountId()
  return {
  };
}
