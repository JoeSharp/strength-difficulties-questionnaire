use axum::Router;
use sdq_api::build_api::{AppState, build_api};
use sdq_db::client_service::ClientServiceSqlxImpl;
use sdq_db::{
    gbo_service::GboServiceSqlxImpl, goal_service::GoalServiceSqlxImpl,
    reporting_period_service::ReportingPeriodServiceSqlxImpl, sdq_service::SdqServiceSqlxImpl,
    statement_service::StatementServiceSqlxImpl, upload_service::UploadServiceSqlxImpl,
};
use sdq_model::DemographicField;
use sdq_service::client::ClientService;
use sdq_service::statement::StatementService;
use sdq_xslx::parser_service::ParserServiceXslxImpl;
use serde_json::Value;
use std::{path::Path, sync::Arc};

mod common;

use crate::common::test_db_pool;

#[tokio::test]
async fn test_demographic_report() {
    let pool = test_db_pool().await;
    let service = ClientServiceSqlxImpl::new(pool);
    let client_id = uuid::Uuid::new_v4();

    // seed test data
    sqlx::query(
        "INSERT INTO client (client_id, code_name, ethnicity) VALUES ($1, 'test', 'White')",
    )
    .bind(client_id)
    .execute(&service.pool)
    .await
    .unwrap();

    let report = service
        .get_demographic_report(DemographicField::Ethnicity)
        .await
        .unwrap();

    assert!(report.counts.iter().any(|count| count.option == "White"));

    sqlx::query("DELETE FROM client WHERE client_id = $1")
        .bind(client_id)
        .execute(&service.pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_upload_example_workbook_through_rest_api() {
    let filename = "Master Data Record 14.09.26 revised.xlsx";
    let workbook_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example-spreadsheets")
        .join(filename);
    let workbook = std::fs::read(workbook_path).expect("example workbook should be readable");

    let pool = test_db_pool().await;
    let statement_service = Arc::new(StatementServiceSqlxImpl::new(pool.clone()));
    let statements = statement_service.get_statements().await.unwrap();
    let state = AppState {
        client_service: Arc::new(ClientServiceSqlxImpl::new(pool.clone())),
        gbo_service: Arc::new(GboServiceSqlxImpl::new(pool.clone())),
        goal_service: Arc::new(GoalServiceSqlxImpl::new(pool.clone())),
        reporting_period_service: Arc::new(ReportingPeriodServiceSqlxImpl::new(pool.clone())),
        sdq_service: Arc::new(SdqServiceSqlxImpl::new(pool.clone())),
        statement_service: statement_service.clone(),
        upload_service: Arc::new(UploadServiceSqlxImpl::new(pool)),
        parse_service: Arc::new(ParserServiceXslxImpl::new(statements)),
    };
    let app = Router::new().nest("/api", build_api(state));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test server should bind");
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let base_url = format!("http://{address}/api");
    let client = reqwest::Client::new();
    let upload_response = client
        .post(format!("{base_url}/upload"))
        .multipart(reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(workbook).file_name(filename),
        ))
        .send()
        .await
        .expect("upload request should reach the API");
    assert!(
        upload_response.status().is_success(),
        "upload failed: {}",
        upload_response.text().await.unwrap()
    );
    let upload_result: Value = upload_response
        .json()
        .await
        .expect("upload response should be JSON");
    let uploaded_client = &upload_result[0]["sdqClient"];
    let client_id = uploaded_client["clientId"]
        .as_str()
        .expect("upload response should contain the client ID")
        .to_string();

    let clients_response = client
        .get(format!("{base_url}/client"))
        .send()
        .await
        .expect("client request should reach the API");
    assert!(clients_response.status().is_success());
    let clients: Value = clients_response
        .json()
        .await
        .expect("client response should be JSON");
    let persisted_client = clients
        .as_array()
        .and_then(|clients| {
            clients
                .iter()
                .find(|client| client["clientId"].as_str() == Some(&client_id))
        })
        .expect("uploaded client should be returned by the client endpoint");

    assert_eq!(persisted_client["codeName"], filename);
    assert_eq!(persisted_client["dateOfBirth"], "2009-08-16");
    assert_eq!(persisted_client["gender"], "MALE");
    assert_eq!(persisted_client["council"], "GLOUCESTER_CITY");
    assert_eq!(persisted_client["ethnicity"], "BLACK");
    assert_eq!(persisted_client["eal"], "YES");
    for (intervention_type, sessions) in [("CCPT", 3), ("PTP", 2), ("CPRT", 8), ("IA", 4)] {
        assert!(
            persisted_client["interventions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|intervention| {
                    intervention["type"] == intervention_type
                        && intervention["sessions"] == sessions
                }),
            "expected {intervention_type} with {sessions} sessions"
        );
    }

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}
