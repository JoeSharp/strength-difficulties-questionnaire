import React from "react";
import AppFeedbackContext from "./AppFeedbackContext";

function useAppFeedbackContext() {
  return React.useContext(AppFeedbackContext);
}

export default useAppFeedbackContext;
