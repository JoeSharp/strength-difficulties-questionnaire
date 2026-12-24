import { useMutation } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_GOAL_URL, type Goal } from "./gboApi";

function useUpdateGoal() {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useMutation<Goal, Error, Goal>({
    mutationFn: async (goal) => {
      const jobId = beginJob("Updating goal");

      try {
        const response = await fetch(BASE_GOAL_URL, {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(goal),
        });

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to update goal: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        return await response.json(); // Goal
      } finally {
        endJob(jobId);
      }
    },
  });
}

export default useUpdateGoal;
