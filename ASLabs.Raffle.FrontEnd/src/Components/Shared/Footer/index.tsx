import { Box, useTheme } from "@mui/material";
import React from "react";
import StyledButton from "../StyledButton";
import Title from "../Title";
import Text from "../Text";
import { FaDiscord, FaTwitter } from "react-icons/fa";
import { flexBoxStyles } from "../NavBar";

export interface FooterProps {}

const Footer: React.FC<FooterProps> = () => {
    const theme = useTheme();

    const wrapperStyle = {
        position: "absolute",
        bottom: "0",
        width: "100vw",
        minHeight: "10vh",
        backgroundColor: theme.palette.secondary.main,
        display: "flex",
        flexDirection: { lg: "row", xs: "column" },
        padding: "2rem",
        justifyContent: "space-between",
    };

    return (
        <Box sx={wrapperStyle}>
            <Box sx={{ order: { lg: "-1", xs: "1" } }}>
                <Title
                    logo
                    dark
                    size="md"
                    justifyContent={{ lg: "left", xs: "center" }}
                    lineHeight="1rem"
                />
                <Text dark size="sm" textAlign={{ lg: "left", xs: "center" }}>
                    COPYRIGHT 2022 ANTISOCIAL LABS ALL RIGHTS RESERVED
                </Text>
            </Box>
            <Box
                sx={{
                    ...flexBoxStyles,
                    flex: "2",
                    justifyContent: { lg: "flex-end", xs: "center" },
                }}
            >
                <StyledButton secondary>
                    <Text size="sm" dark bold>
                        Home
                    </Text>
                </StyledButton>
                <StyledButton secondary>
                    <Text size="sm" dark bold>
                        Utility
                    </Text>
                </StyledButton>
                <StyledButton secondary>
                    <Text size="sm" dark bold>
                        Token
                    </Text>
                </StyledButton>
                <StyledButton secondary>
                    <Text size="sm" dark bold>
                        T&CS
                    </Text>
                </StyledButton>
                <Box sx={{ display: "flex", justifyContent: "center" }}>
                    <StyledButton secondary>
                        <FaTwitter size="2rem" />
                    </StyledButton>
                    <StyledButton secondary>
                        <FaDiscord size="2rem" />
                    </StyledButton>
                </Box>
                <StyledButton secondary>
                    <Text size="sm" dark bold>
                        BACK TO TOP^
                    </Text>
                </StyledButton>
            </Box>
        </Box>
    );
};

export default Footer;
