import { useQuery } from "@tanstack/react-query";
import useAppFeedbackContext from "@/context/AppFeedbackContext";
import { BASE_CLIENT_URL, type ClientFile, parseFile } from "./clientApi";

function useClient(clientId?: string) {
  const { addNotification, beginJob, endJob } = useAppFeedbackContext();

  return useQuery<ClientFile>({
    queryKey: ["clientFile", clientId],
    queryFn: async () => {
      const jobId = beginJob("Fetching file");

      try {
        const response = await fetch(`${BASE_CLIENT_URL}/${clientId}`);

        if (!response.ok) {
          addNotification(
            "danger",
            response.status,
            "Failed to fetch scores: " + response.statusText,
          );
          throw new Error("Network response was not ok");
        }

        const json = await response.json();
        return parseFile(json);
      } finally {
        endJob(jobId);
      }
    },
    enabled: !!clientId, // only run when uuid is defined
  });
}

export default useClient;
