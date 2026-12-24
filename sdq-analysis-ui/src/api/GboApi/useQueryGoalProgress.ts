import { useMutation } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_GOAL_URL, type GoalProgress, type GoalQueryDTO } from "./gboApi";

function useQueryGoalProgress() {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();
  return useMutation<GoalProgress[], Error, GoalQueryDTO>({
    mutationFn: async (query) => {
      const jobId = beginJob("Querying goal progress");

      try {
        const response = await fetch(`${BASE_GOAL_URL}/query`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(query),
        });

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to query goal progress: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        return await response.json(); // List<GoalProgress>
      } finally {
        endJob(jobId);
      }
    },
  });
}

export default useQueryGoalProgress;
