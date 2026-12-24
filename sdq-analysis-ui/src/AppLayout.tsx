import React from "react";
import AppFeedbackStream from "./components/AppFeedbackStream/AppFeedbackStream";

import SdqNav from "./components/SdqNav";
import { Outlet } from "react-router";

const AppLayout: React.FC = () => {
  return (
    <div className="container-fluid py-3">
      <SdqNav />
      <AppFeedbackStream />
      <Outlet />
    </div>
  );
};

export default AppLayout;
