import React, { CSSProperties } from "react";
import { ThemeProvider } from "@mui/material/styles";
import { theme } from "./Theme/theme";
import { BrowserRouter as Router, Routes, Route, Navigate } from "react-router-dom";
import Home from "./Components/Home";

import NavBar from "./Components/Shared/NavBar";
import Footer from "./Components/Shared/Footer";

const wrapperStyle: CSSProperties = {
    backgroundColor: theme.palette.primary.dark,
    position: "relative",
    minHeight: "100vh",
    width: "100vw",
};

function App() {
    return (
        <ThemeProvider theme={theme}>
            <div className="App" style={wrapperStyle}>
                <Router>
                    <NavBar />
                    <Routes>
                        <Route path="/" element={<Home />} />
                        <Route path="*" element={<Navigate to="/" />} />
                    </Routes>
                    <Footer />
                </Router>
            </div>
        </ThemeProvider>
    );
}

export default App;
