import React from "react";
import { Checkbox, CheckboxProps, useTheme } from "@mui/material";
import { Favorite, FavoriteBorder } from "@mui/icons-material";

export interface StyledCheckboxProps {
    heart?: boolean;
    invertHover?: boolean;
    circle?: boolean;
}

interface Props extends StyledCheckboxProps, CheckboxProps {}

const StyledCheckbox: React.FC<Props> = ({
    heart = false,
    invertHover = false,
    circle = false,
    ...props
}) => {
    const theme = useTheme();

    const checkedColor = invertHover ? theme.palette.primary.main : theme.palette.secondary.main;
    const checkedBackgroundColor = invertHover
        ? theme.palette.secondary.main
        : theme.palette.primary.main;

    const style = {
        "& > *": {
            color: "white",
        },
        "&.Mui-checked": {
            color: checkedColor,
            "& > *": {
                color: checkedColor,
            },
            backgroundColor: checkedBackgroundColor,
        },
        backgroundColor: theme.palette.primary.main,
        padding: "1rem",
        borderRadius: circle ? "50%" : "0",
    };

    const icon = heart ? <FavoriteBorder /> : props.icon;
    const checkedIcon = heart ? <Favorite /> : props.checkedIcon;

    return <Checkbox sx={style} icon={icon} checkedIcon={checkedIcon} {...props}></Checkbox>;
};

export default StyledCheckbox;
