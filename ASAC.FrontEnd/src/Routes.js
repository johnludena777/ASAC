import React from "react";
import { Routes as BrowserRoutes, Route } from "react-router-dom";
import { School, Home, TokenDetails, TestnetUtils } from "./pages";

export const Routes = () => {
  return (
    <BrowserRoutes>
      <Route exact path="/" element={<Home />} />
      <Route path="school">
        <Route index element={<School />}></Route>
        <Route path=":id" element={<TokenDetails />}></Route>
      </Route>
      <Route path="testnet" element={<TestnetUtils />} />
    </BrowserRoutes>
  );
};
