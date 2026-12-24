import React from "react";
import type { IAppFeedbackState } from "./useAppFeedback";

const DEFAULT_CONTEXT: IAppFeedbackState = {
  items: [],
  beginJob: () => {
    console.error("AppFeedbackContext provider is missing");
    return -1;
  },
  endJob: () => console.error("AppFeedbackContext provider is missing"),
  addNotification: () => console.error("AppFeedbackContext provider is missing"),
  dismissNotification: () =>
    console.error("AppFeedbackContext provider is missing"),
};

const AppFeedbackContext = React.createContext<IAppFeedbackState>(DEFAULT_CONTEXT);

export default AppFeedbackContext;
