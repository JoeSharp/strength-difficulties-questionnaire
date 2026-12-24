import { useMutation } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_GOAL_URL, type GboSubmission } from "./gboApi";

function useSubmitGbo() {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useMutation<void, Error, GboSubmission>({
    mutationFn: async (gboSubmission) => {
      const jobId = beginJob("Submitting score");

      try {
        const response = await fetch(`${BASE_GOAL_URL}/score`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(gboSubmission),
        });

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to submit score: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        // No body expected (201 Created)
      } finally {
        endJob(jobId);
      }
    },
  });
}

export default useSubmitGbo;
