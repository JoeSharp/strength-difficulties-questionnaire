# SDQ Analysis API Bruno collection

Open this directory as a collection in Bruno and select the `Local` environment.
The default base URL is `http://localhost:8080/api`, matching the Rust API port
in `local/docker-compose.yaml`. For a directly run API, change `baseUrl` to
`http://localhost:3000/api`.

The create-client, create-goal, and create-reporting-period requests save their
returned IDs as runtime variables for dependent requests. There is no API
authentication configured.

The analysis `Admin / Clear all client data` request is destructive. Deleting
an analysis client or reporting period also cascades to associated data.

The analysis `Uploads / Upload workbook` request is multipart. Attach a
workbook using a `file` form field in Bruno's body editor before sending it.
