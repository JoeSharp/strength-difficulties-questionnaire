import { useMutation } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import {
  BASE_SDQ_URL,
  type SdqQueryDTO,
  type SdqSubmissionSummaryByClient,
} from "./sdqApi";

function useQuerySdq() {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();
  return useMutation<SdqSubmissionSummaryByClient, Error, SdqQueryDTO>({
    mutationFn: async (query) => {
      const jobId = beginJob("Querying SDQ summaries");

      try {
        const response = await fetch(`${BASE_SDQ_URL}/query`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(query),
        });

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to query SDQ summaries: " + response.statusText,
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

export default useQuerySdq;
