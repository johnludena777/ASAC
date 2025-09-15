import { Dialog } from "@mui/material/";
import { styled } from "@mui/material/styles";

const StyledDialog = styled(Dialog)(({ theme }) => ({
    "& .MuiPaper-root": {
        backgroundColor: theme.palette.primary.dark,
    },
}));

export default StyledDialog;
