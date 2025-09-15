import React from "react";
import { Typography, TypographyProps, useTheme } from "@mui/material";

export type textSizes = "xl" | "lg" | "md" | "sm" | "xs";

export interface TextProps {
    size?: textSizes;
    bold?: boolean;
    secondary?: boolean;
    subtext?: boolean;
    dark?: boolean;
}

interface Props extends TextProps, TypographyProps {}

const Text: React.FC<Props> = ({
    bold = false,
    secondary = false,
    subtext = false,
    dark = false,
    size = "md",
    variant,
    children,
    sx,
    ...props
}) => {
    const theme = useTheme();

    const style = {
        color: secondary
            ? theme.palette.text.secondary
            : subtext
            ? theme.palette.text.disabled
            : dark
            ? theme.palette.primary.main
            : theme.palette.text.primary,
        fontWeight: bold ? "bold" : "normal",
        lineHeight: props.lineHeight
            ? props.lineHeight
            : size === "xl"
            ? "5rem"
            : size === "lg"
            ? "2.5rem"
            : size === "sm"
            ? "1.25rem"
            : size === "xs"
            ? "0.7rem"
            : "1rem",
        ...sx,
    };

    variant = variant
        ? variant
        : size === "xl"
        ? "h1"
        : size === "lg"
        ? "h3"
        : size === "md"
        ? "h6"
        : size === "sm"
        ? "body2"
        : size === "xs"
        ? "subtitle2"
        : "body1";

    return (
        <Typography sx={style} {...props} variant={variant}>
            {children}
        </Typography>
    );
};

export default Text;
