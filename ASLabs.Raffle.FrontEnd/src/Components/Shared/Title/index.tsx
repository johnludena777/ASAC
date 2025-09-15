import { Box, TypographyProps } from "@mui/material";
import React from "react";
import Text from "../Text";

export interface TitleProps {
    size?: "lg" | "md" | "sm";
    logo?: boolean;
    dark?: boolean;
}

interface Props extends TitleProps, TypographyProps {}

const Title: React.FC<Props> = ({ size, logo = false, dark = false, children, ...props }) => {
    const style = {
        display: "flex",
        gap: "1rem",
        justifyContent: props.justifyContent,
        alignItems: "flex-end",
        paddingBottom: "0.5rem",
    };

    const variant = size === "lg" ? "h3" : size === "md" ? "h4" : "h5";

    return (
        <Box sx={style}>
            <img
                src={
                    dark
                        ? "https://storage.googleapis.com/aslabs-raffle-assets/Logo/logo_dark.svg"
                        : "https://storage.googleapis.com/aslabs-raffle-assets/Logo/logo.svg"
                }
                alt="AntiSocial Labs Logo"
            />
            <div>
                <Text dark={dark} variant={variant} {...props}>
                    {logo ? "ANTANTISOCIAL LABS" : children}
                </Text>
            </div>
        </Box>
    );
};

export default Title;
