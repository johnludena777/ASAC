import React from "react";
import { ButtonProps, useTheme, Button, Box } from "@mui/material";
import { Person, KeyboardArrowUpRounded, AddPhotoAlternate } from "@mui/icons-material";
import Text from "../Text";

export interface StyledButtonProps {
    secondary?: boolean;
    tertiary?: boolean;
    light?: boolean;
    dark?: boolean;
    circle?: boolean;
    square?: boolean;
    toTop?: boolean;
    profile?: boolean;
    chooseNFT?: boolean;
    disableHoverStyles?: boolean;
}

interface Props extends StyledButtonProps, ButtonProps {}

const StyledButton: React.FC<Props> = ({
    secondary = false,
    tertiary = false,
    light = false,
    dark = false,
    circle = false,
    square = false,
    toTop = false,
    profile = false,
    chooseNFT = false,
    disableHoverStyles = false,
    children,
    sx,
    ...props
}) => {
    const theme = useTheme();

    const fontColor = props.color
        ? props.color
        : chooseNFT
        ? theme.palette.text.disabled
        : secondary
        ? theme.palette.primary.dark
        : theme.palette.common.white;

    const style = {
        color: fontColor,
        "& > *": {
            color: fontColor,
        },
        "&:hover": !disableHoverStyles && {
            color: theme.palette.primary.dark,
            "& > *": {
                color: theme.palette.primary.dark,
            },
            backgroundColor: theme.palette.secondary.main,
        },
        backgroundColor: secondary
            ? theme.palette.secondary.main
            : light
            ? theme.palette.primary.light
            : dark
            ? theme.palette.primary.dark
            : theme.palette.primary.main,
        fontSize: chooseNFT ? "6rem" : "1rem",
        outline: tertiary || chooseNFT ? `3px solid ${theme.palette.primary.light}` : "",
        outlineOffset: "-3px",
        padding: circle || square ? "0" : chooseNFT ? "2rem 3rem" : "1rem 1rem",
        aspectRatio: circle || square || chooseNFT ? "1" : "inherit",
        borderRadius: circle ? "50%" : "0",
        ...sx,
    };

    return (
        <Button sx={style} {...props}>
            {children}
            {toTop && <KeyboardArrowUpRounded fontSize="large" />}
            {profile && <Person fontSize="large" />}
            {chooseNFT && (
                <Box>
                    <AddPhotoAlternate fontSize="inherit" sx={{ marginBottom: "-3rem" }} />
                    <Text subtext>Choose Your NFT</Text>
                </Box>
            )}
        </Button>
    );
};

export default StyledButton;
