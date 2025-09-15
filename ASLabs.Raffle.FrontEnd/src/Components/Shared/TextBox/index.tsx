import React from "react";
import { Box, BoxProps, useTheme } from "@mui/material";
import Text from "../Text";

export interface TextBoxProps {
    secondary?: boolean;
    tertiary?: boolean;
    justifyCenter?: boolean;
    justifyRight?: boolean;
    bold?: boolean;
    arrow?: boolean;
}

interface Props extends TextBoxProps, BoxProps {}

const TextBox: React.FC<Props> = ({
    secondary = false,
    tertiary = false,
    justifyCenter = false,
    justifyRight = false,
    bold = false,
    arrow = false,
    children,
    ...props
}) => {
    const theme = useTheme();

    const backgroundColor = secondary
        ? theme.palette.primary.dark
        : tertiary
        ? theme.palette.common.white
        : theme.palette.primary.main;

    const style = {
        bgcolor: backgroundColor,
        border: !secondary && !tertiary ? `3px solid ${theme.palette.primary.light}` : null,
        padding: "1rem",
        display: "flex",
        alignItems: justifyCenter ? "center" : justifyRight ? "flex-end" : "flex-start",
        justifyContent: justifyCenter ? "center" : justifyRight ? "flex-end" : "flex-start",
        marginTop: arrow ? "1.5rem" : "inherit",
        position: "relative",
        "&::before": arrow
            ? {
                  content: '" "',
                  position: "absolute",
                  top: "-1.5rem",
                  left: "50%",
                  height: "0",
                  width: "0",
                  borderLeft: "1.5rem solid transparent",
                  borderRight: "1.5rem solid transparent",
                  borderBottom: `1.5rem solid ${backgroundColor}`,
              }
            : {},
    };

    return (
        <Box sx={style} {...props}>
            <Text dark={tertiary} bold={bold}>
                {children}
            </Text>
        </Box>
    );
};

export default TextBox;
