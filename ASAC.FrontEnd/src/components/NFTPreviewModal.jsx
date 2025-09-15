import React from "react";
import { Dialog, DialogActions, Grid, CardMedia } from "@mui/material";
import { SecondaryButton, Heading } from "../shared";
import { DialogNft } from "../assets/images";
import ClearRoundedIcon from "@mui/icons-material/ClearRounded";
import { useSchool } from "../near";

export const NFTPreviewModal = ({ open, tokenId, payTution, handleClose }) => {
  const { payTuition } = useSchool();
  return (
    <Dialog open={open} onClose={handleClose}>
      <Grid
        container
        direction="row"
        sx={{
          backgroundColor: "#292929",
          p: 2.5,
          pb: 1.5,
          width: "625px",
          maxWidth: "100%",
        }}
      >
        <Grid container item sx={{ flexWrap: "wrap-reverse" }}>
          <Grid item xs={12} sm={5}>
            <CardMedia
              component="img"
              src={DialogNft}
              alt="asac"
              sx={{
                maxWidth: "100%",
                objectFit: "cover",
                width: "100%",
                display: "inline-block",
              }}
            ></CardMedia>
          </Grid>
          <Grid
            item
            xs={12}
            sm={7}
            sx={{
              display: "flex",
              flexDirection: { xs: "column-reverse", sm: "row" },
            }}
          >
            <Heading
              variant="h3"
              color="#FFB539"
              sx={{
                flexGrow: "1",
                pl: { xs: 0, sm: 4 },
                mb: { xs: 1, sm: 0 },
                fontSize: { xs: "28px" },
                color: "#FFB539",
              }}
            >
              You have 1323 $ASAC
            </Heading>
            <ClearRoundedIcon
              sx={{ color: "#fff", cursor: "pointer", mb: { xs: 2, sm: 0 } }}
              onClick={handleClose}
            />
          </Grid>
        </Grid>
        <Grid
          item
          xs={12}
          sx={{
            display: "flex",
            mt: "-18px",
            flexDirection: { xs: "column", sm: "row" },
          }}
        >
          <Heading
            variant="h3"
            sx={{
              flexGrow: { xs: "0", sm: "1" },
              mt: 2.5,
              fontSize: { xs: "28px" },
            }}
            color="#fff"
          >
            ASAC #2923
          </Heading>
          <DialogActions
            sx={{
              p: 0,
              display: "flex",
              flexDirection: "column",
              alignItems: { xs: "flex-start", sm: "flex-end" },
            }}
          >
            <Heading
              variant="h5"
              color="#FFB539"
              sx={{ textAlign: "right", fontFamily: "Bebas Neue" }}
            >
              125 $ASAC
            </Heading>
            <SecondaryButton handleClick={() => payTuition(tokenId)}>
              Pay Tuition
            </SecondaryButton>
          </DialogActions>
        </Grid>
      </Grid>
    </Dialog>
  );
};
