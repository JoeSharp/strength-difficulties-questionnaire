import React from "react";
import useAppFeedback from "./useAppFeedback";
import AppFeedbackContext from "./AppFeedbackContext";

export default function AppFeedbackContextProvider({
  children,
}: React.PropsWithChildren) {
  const value = useAppFeedback();

  return (
    <AppFeedbackContext.Provider value={value}>
      {children}
    </AppFeedbackContext.Provider>
  );
}
