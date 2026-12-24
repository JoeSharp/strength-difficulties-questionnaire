import React from "react";
import { Link, useParams } from "react-router";
import useClient from "@/api/ClientApi/useClient";
import ClientCard from "@/pages/ClientFilePage/ClientListView/ClientCard";
import AssessorPicker from "@/components/AssessorPicker/AssessorPicker";
import { DEFAULT_ASSESSOR, type Assessor } from "@/api/types";

import ClientGoals from "./ClientGoals";
import SdqReportingPeriods from "./SdqReportingPeriods";

function ClientFilePage() {
  const { id } = useParams();
  const { data: client } = useClient(id);
  const [assessor, setAssessor] = React.useState<Assessor>(DEFAULT_ASSESSOR);

  if (!client) {
    return <p role="status">Loading client file...</p>;
  }

  return (
    <div>
      <h2>
        <Link to="..">Client List</Link> &gt; Client file {client.codeName}
      </h2>
      <ClientCard client={client} includeHeader={false} />

      <div className="form-group">
        <label htmlFor="assessor">View as Assessor</label>
        <AssessorPicker value={assessor} onChange={setAssessor} />
      </div>

      <ClientGoals assessor={assessor} clientId={client.clientId} />
      <SdqReportingPeriods assessor={assessor} clientId={client.clientId} />
    </div>
  );
}

export default ClientFilePage;
