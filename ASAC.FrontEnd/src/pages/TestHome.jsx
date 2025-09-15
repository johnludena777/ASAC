import React, { useEffect, useState } from "react";
import { Grid } from "@mui/material";
import { Box } from "@mui/system";
import { PrimaryButton } from "../shared";
import { useNearLogin, useSchool } from "../near";
import { TokenCard } from "../shared";
import { Heading } from "../shared";

const SchooledTokenCard = ({ token }) => {
  const school = useSchool();

  const now = Date.now() * 1000000;

  const getAction = () => {
    if (!token.status) {
      return {
        actionText: "pay tuition",
        action: () => school.payTuition(token.token_id),
      };
    }
    if (!token.status.start_time) {
      return {
        actionText: "enroll",
        action: () => school.enroll(token.token_id),
      };
    }
    if (token.status.unlock_at >= now) {
      return {
        actionText: "withdraw",
        action: () => school.withdraw(token.token_id),
      };
    }
    if (token.status.unlock_at < now) {
      return {
        actionText: "graduate",
        action: () => school.graduate(token.token_id),
      };
    }
    return {
      actionText: "??",
      action: () => {},
    };
  };

  const { actionText, action } = getAction();

  return (
    <TokenCard
      art={token.metadata.media}
      name={`ASAC #${token.metadata.title}`}
      actionText={actionText}
      onClick={action}
    />
  );
};

export const TestHome = () => {
  const account = useNearLogin();
  console.log("TestHome called");
  console.log({ account });
  const school = useSchool();
  const [ownTokens, setOwnTokens] = useState([]);
  const [schoolTokens, setSchoolTokens] = useState([]);
  console.log({ school });
  useEffect(() => {
    const enrichToken = async (token) => {
      const traits = await school.getNftTraits(token.token_id);
      const status = await school.getTokenTuitionStatus(token.token_id);

      return {
        ...token,
        traits: traits?.traits || [],
        status,
      };
    };

    school
      .getNftsForOwner()
      .then((tokens) => Promise.all(tokens.map(enrichToken)))
      .then((r) => {
        console.log("nfts", r);
        setOwnTokens(r);
      });
  }, []);

  useEffect(() => {
    const enrichEnrolledToken = async (token) => {
      const nft = await school.getNft(token.token_id);

      return {
        ...nft,
        status: token,
      };
    };

    school
      .getNftsEnrolledForOwner()
      .then((tokens) => Promise.all(tokens.map(enrichEnrolledToken)))
      .then((r) => {
        console.log("enrolled", r);
        setSchoolTokens(r);
      });
  }, []);

  if (!account.isLoggedIn) {
    return (
      <Grid
        sx={{
          mt: 2.875,
          maxWidth: "100% !important",
        }}
      >
        <Box sx={{ px: 3.25, display: "flex", flexDirection: "column" }}>
          <Box>
            <PrimaryButton onClick={account.signIn}>
              Connect wallet
            </PrimaryButton>
          </Box>
        </Box>
      </Grid>
    );
  }

  return (
    <Grid
      sx={{
        mt: 2.875,
        maxWidth: "100% !important",
      }}
    >
      <Heading variant="h3">School tokens</Heading>
      <Grid
        item
        container
        xs={12}
        direction="row"
        columnSpacing={2}
        sx={{ mb: 3 }}
      >
        {schoolTokens.map((token) => (
          <Grid item xs={4} lg={2}>
            <SchooledTokenCard token={token} />
          </Grid>
        ))}
      </Grid>
      <Heading variant="h3">My tokens</Heading>
      <Grid
        item
        container
        xs={12}
        direction="row"
        columnSpacing={2}
        sx={{ mb: 3 }}
        spacing={2}
      >
        {ownTokens.map((token) => (
          <Grid item xs={4} lg={2}>
            <SchooledTokenCard token={token} />
          </Grid>
        ))}
      </Grid>
    </Grid>
  );
};
