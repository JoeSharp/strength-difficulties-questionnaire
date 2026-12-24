import { useQuery } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_GOAL_URL, type GoalProgress } from "./gboApi";
import type { Assessor } from "@/api/types";

function useGoalProgress(goalId: string, assessor: Assessor) {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useQuery<GoalProgress>({
    queryKey: ["goalProgress", goalId, assessor],
    enabled: !!goalId,
    queryFn: async () => {
      const jobId = beginJob("Fetching goal");

      try {
        const response = await fetch(
          `${BASE_GOAL_URL}/${goalId}/progress/${assessor}`,
        );

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to fetch goal: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        return await response.json();
      } finally {
        endJob(jobId);
      }
    },
  });
}

export default useGoalProgress;
