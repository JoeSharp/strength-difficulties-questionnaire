import { useQuery } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import {
  BASE_REPORTING_PERIOD_URL,
  type ReportingPeriod,
} from "./reportingPeriodApi";

function useReportingPeriods(clientId: string) {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useQuery<ReportingPeriod[]>({
    queryKey: ["reportingPeriods", clientId],
    queryFn: async () => {
      const jobId = beginJob("Querying reporting periods");

      try {
        const response = await fetch(
          `${BASE_REPORTING_PERIOD_URL}/forClient/${clientId}`,
          {
            method: "GET",
            headers: { "Content-Type": "application/json" },
          },
        );

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to query reporting periods: " + response.statusText,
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

export default useReportingPeriods;
