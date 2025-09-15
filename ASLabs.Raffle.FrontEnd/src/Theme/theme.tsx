import { createTheme } from "@mui/material/styles/";

export const theme = createTheme({
    typography: {
        fontFamily: "Pixel Maz",
        allVariants: {
            fontFamily: "Pixel Maz",
        },
        h1: {
            fontSize: "8rem", // 128px
            fontWeight: "bold",
        },
        h2: {
            fontSize: "6rem", // 96px
            fontWeight: "bold",
        },
        h3: {
            fontSize: "4.5rem", // 72px
            fontWeight: "bold",
        },
        h4: {
            fontSize: "3.375rem", // 54px
        },
        h6: {
            fontSize: "2.5rem", // 40px
        },
        body1: {
            fontSize: "2.25rem", // 36px
        },
        body2: {
            fontSize: "1.875rem", // 30px
        },
        subtitle1: {
            fontSize: "1.5rem", // 24px
        },
        subtitle2: {
            fontSize: "1.125rem", // 18px
        },
    },
    palette: {
        primary: {
            main: "#1d1f31",
            dark: "#151724",
            light: "#292b42",
        },
        secondary: {
            main: "#d6fd7c",
            light: "#fcfbe7",
        },
        text: {
            primary: "#fff",
            secondary: "#d6fd7c",
            disabled: "#444550",
        },
        background: {
            default: "#1d1f31",
            paper: "#292B42",
        },
    },
});
