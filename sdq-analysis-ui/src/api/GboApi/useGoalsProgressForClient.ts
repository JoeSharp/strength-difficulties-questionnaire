import { useQuery } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_GOAL_URL, type GoalProgress } from "./gboApi";
import type { Assessor } from "../types";

function useGoalsForClient(clientId: string, assessor: Assessor) {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useQuery<GoalProgress[], void>({
    queryKey: ["goalsProgressForClient", clientId, assessor],
    queryFn: async () => {
      const jobId = beginJob("Fetching goals");

      try {
        const response = await fetch(
          `${BASE_GOAL_URL}/forClient/${clientId}/progress/${assessor}`,
        );

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to fetch goals: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        return await response.json();
      } finally {
        endJob(jobId);
      }
    },
    enabled: !!clientId && !!assessor,
  });
}

export default useGoalsForClient;
