import React from "react";
import { styled } from "@mui/material/styles";
import { Checkbox as MUICheckbox } from "@mui/material";

const Icon = styled("span")(({ theme }) => ({
  width: 16,
  height: 16,
  display:'flex',
  border: "1px solid #FFB539",
  "@media (min-width:600px)": {
    margin: "0 11px",
  },
  backgroundColor: theme.palette.mode === "dark" ? "#394b59" : "transparent",
  ".Mui-focusVisible &": {
    outline: "2px auto rgba(19,124,189,.6)",
    outlineOffset: 2,
  },
  "input:disabled ~ &": {
    boxShadow: "none",
    background:
      theme.palette.mode === "dark"
        ? "rgba(57,75,89,.5)"
        : "rgba(206,217,224,.5)",
  },
}));

const CheckedIcon = styled(Icon)({
  backgroundColor: "#FFB539",
  backgroundImage:
    "linear-gradient(180deg,hsla(0,0%,100%,.1),hsla(0,0%,100%,0))",
  "&:before": {
    display: "block",
    width: 16,
    height: 16,
    backgroundImage:
      "url(\"data:image/svg+xml;charset=utf-8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath" +
      " fill-rule='evenodd' clip-rule='evenodd' d='M12 5c-.28 0-.53.11-.71.29L7 9.59l-2.29-2.3a1.003 " +
      "1.003 0 00-1.42 1.42l3 3c.18.18.43.29.71.29s.53-.11.71-.29l5-5A1.003 1.003 0 0012 5z' fill='%23fff'/%3E%3C/svg%3E\")",
    content: '""',
  },
  "input:hover ~ &": {
    backgroundColor: "#FFB539",
  },
});

// Inspired by blueprintjs
const CustomCheckbox = (props) => {
  return (
    <MUICheckbox
      sx={{
        "&:hover": { bgcolor: "transparent" },
      }}
      disableRipple
      color="default"
      checkedIcon={<CheckedIcon />}
      icon={<Icon />}
      inputProps={{ "aria-label": "Custom Checkbox" }}
      {...props}
    />
  );
};

export const Checkbox = (props) => {
  const { text, onChange, checked } = props;
  return (
    <CustomCheckbox name={text} onChange={(e) => onChange(e.target.checked)} checked={checked} />
  );
};
