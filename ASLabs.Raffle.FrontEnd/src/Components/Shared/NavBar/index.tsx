import { Box, IconButton, useTheme } from "@mui/material";
import React from "react";
import StyledButton from "../StyledButton";
import Title from "../Title";
import Text from "../Text";
import { HiMenu } from "react-icons/hi";
import { ImTicket } from "react-icons/im";
import StyledDialog from "../StyledDialog";

export interface NavBarProps {}

export const flexBoxStyles = {
    display: "flex",
    gap: "1rem",
    flexDirection: { lg: "row", xs: "column" },
};

const NavBar: React.FC<NavBarProps> = () => {
    const theme = useTheme();
    const [navMenuOpen, setNavMenuOpen] = React.useState(false);

    const style = {
        position: "sticky",
        top: "0",
        width: "100vw",
        backgroundColor: theme.palette.primary.main,
        borderBottom: `3px solid ${theme.palette.primary.light}`,
        display: "flex",
        gap: "1.5rem",
        zIndex: "100",
        padding: "0rem 2rem",
        height: "10vh",
        alignItems: "center",
        justifyContent: "space-between",
    };

    const desktopMenuStyle = {
        ...flexBoxStyles,
        justifyContent: "space-between",
        flex: "2",
        display: { lg: "flex", xs: "none" },
    };

    const mobileMenuButtonStyle = {
        display: { lg: "none", xs: "flex" },
        color: theme.palette.common.white,
    };

    const mobileMenuStyle = {
        ...flexBoxStyles,
        width: "60%",
        justifyContent: "center",
        marginInline: "auto",
    };

    const handleOpenNavMenu = () => {
        setNavMenuOpen(true);
    };

    const handleCloseNavMenu = () => {
        setNavMenuOpen(false);
    };

    const utility = (
        <StyledButton light>
            <Text size="sm">Utility</Text>
        </StyledButton>
    );

    const token = (
        <StyledButton light>
            <Text size="sm">Token</Text>
        </StyledButton>
    );

    const createRaffle = (
        <StyledButton secondary>
            <Text size="sm" dark>
                + Create Raffle
            </Text>
        </StyledButton>
    );

    const myRaffles = (
        <StyledButton light>
            <Text size="sm">My Raffles</Text>
        </StyledButton>
    );

    const connectWallet = (
        <StyledButton tertiary>
            <Text size="sm">Connect Wallet</Text>
        </StyledButton>
    );

    const backLink = (
        <Text
            secondary
            onClick={handleCloseNavMenu}
            sx={{
                padding: "1rem",
                textAlign: "right",
                cursor: "pointer",
            }}
        >
            &lt; BACK
        </Text>
    );

    const rafflesButton = (
        <StyledButton dark disableHoverStyles>
            <Box sx={{ display: "flex", alignItems: "center", gap: "1rem" }}>
                <ImTicket
                    color={theme.palette.text.secondary}
                    size="60"
                    style={{
                        padding: "0.5rem",
                        borderRadius: "50%",
                        backgroundColor: theme.palette.primary.light,
                        aspectRatio: "1",
                    }}
                />
                <Box sx={{ display: "flex", flexDirection: "column", textAlign: "left" }}>
                    <Text>Raffles</Text>
                    <Text subtext size="sm">
                        WIN NFTS, PRIZES & MORE WITH CRYPTO
                    </Text>
                </Box>
            </Box>
        </StyledButton>
    );

    const desktopNavMenu = (
        <Box sx={desktopMenuStyle}>
            <Box sx={flexBoxStyles}>
                {utility}
                {token}
            </Box>
            <Box sx={flexBoxStyles}>
                {createRaffle}
                {myRaffles}
                {connectWallet}
            </Box>
        </Box>
    );

    const mobileNavMenu = (
        <>
            <IconButton onClick={handleOpenNavMenu} sx={mobileMenuButtonStyle}>
                <HiMenu />
            </IconButton>
            <StyledDialog fullScreen open={navMenuOpen}>
                {backLink}

                <Box sx={mobileMenuStyle}>
                    {createRaffle}
                    {connectWallet}
                    {utility}
                    {rafflesButton}
                    {token}
                </Box>
            </StyledDialog>
        </>
    );

    return (
        <Box sx={style}>
            <Title logo size="md"></Title>
            {desktopNavMenu}
            {mobileNavMenu}
        </Box>
    );
};

export default NavBar;
