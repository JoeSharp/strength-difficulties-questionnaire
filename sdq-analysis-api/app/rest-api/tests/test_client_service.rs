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
use sdq_xslx::parser_service::ParserServiceXslxImpl;
use serde_json::{Value, json};
use sqlx::{Pool, Postgres};
use std::{env, path::Path, sync::Arc};

use dotenvy::dotenv;

async fn test_db_pool() -> Pool<Postgres> {
    dotenv().ok();

    let url =
        env::var("SDQ_TEST_DATABASE_URL").expect("SDQ_TEST_DATABASE_URL must be set for tests");

    Pool::<Postgres>::connect(&url)
        .await
        .expect("failed to connect to test db")
}

async fn start_test_api() -> (String, tokio::task::JoinHandle<()>) {
    let pool = test_db_pool().await;
    let statement_service = Arc::new(StatementServiceSqlxImpl::new(pool.clone()).await.unwrap());
    let state = AppState {
        client_service: Arc::new(ClientServiceSqlxImpl::new(pool.clone())),
        gbo_service: Arc::new(GboServiceSqlxImpl::new(pool.clone())),
        goal_service: Arc::new(GoalServiceSqlxImpl::new(pool.clone())),
        reporting_period_service: Arc::new(ReportingPeriodServiceSqlxImpl::new(pool.clone())),
        sdq_service: Arc::new(SdqServiceSqlxImpl::new(pool.clone())),
        statement_service: statement_service.clone(),
        upload_service: Arc::new(UploadServiceSqlxImpl::new(pool)),
        parse_service: Arc::new(ParserServiceXslxImpl::new(statement_service)),
    };
    let app = Router::new().nest("/api", build_api(state));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test server should bind");
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    (format!("http://{address}/api"), server)
}

async fn upload_workbook(client: &reqwest::Client, base_url: &str, filename: &str) -> String {
    let workbook_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../example-spreadsheets")
        .join(filename);
    let workbook = std::fs::read(workbook_path).expect("example workbook should be readable");
    let response = client
        .post(format!("{base_url}/upload"))
        .multipart(reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(workbook).file_name(filename.to_string()),
        ))
        .send()
        .await
        .expect("upload request should reach the API");
    assert!(
        response.status().is_success(),
        "upload failed: {}",
        response.text().await.unwrap()
    );
    let upload_result: Value = response
        .json()
        .await
        .expect("upload response should be JSON");

    upload_result[0]["sdqClient"]["clientId"]
        .as_str()
        .expect("upload response should contain the client ID")
        .to_string()
}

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
async fn test_create_and_update_client_through_rest_api() {
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let new_client = json!({
        "codeName": "REST-created client",
        "dateOfBirth": "2015-04-03",
        "ethnicity": "WHITE_BRITISH",
        "fundingSources": [],
        "interventions": [],
        "disabilityTypes": [],
        "aces": {}
    });

    let create_response = client
        .post(format!("{base_url}/client"))
        .json(&new_client)
        .send()
        .await
        .expect("client creation request should reach the API");
    assert!(create_response.status().is_success());
    let created_client: Value = create_response
        .json()
        .await
        .expect("client creation response should be JSON");
    let client_id = created_client["clientId"]
        .as_str()
        .expect("created client should have a generated ID")
        .to_string();
    assert_eq!(created_client["codeName"], "REST-created client");

    let updated_client = json!({
        "clientId": client_id,
        "codeName": "REST-updated client",
        "dateOfBirth": "2015-04-03",
        "fundingSources": [],
        "interventions": [],
        "disabilityTypes": [],
        "aces": {}
    });
    let update_response = client
        .put(format!("{base_url}/client"))
        .json(&updated_client)
        .send()
        .await
        .expect("client update request should reach the API");
    assert!(update_response.status().is_success());
    let updated_client_response: Value = update_response
        .json()
        .await
        .expect("client update response should be JSON");
    assert_eq!(updated_client_response["codeName"], "REST-updated client");

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_create_goal_submit_scores_and_get_progress_through_rest_api() {
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let create_client_response = client
        .post(format!("{base_url}/client"))
        .json(&json!({
            "codeName": "Goal API client",
            "ethnicity": "WHITE_BRITISH",
            "fundingSources": [],
            "interventions": [],
            "disabilityTypes": [],
            "aces": {}
        }))
        .send()
        .await
        .expect("client creation request should reach the API");
    assert!(create_client_response.status().is_success());
    let created_client: Value = create_client_response
        .json()
        .await
        .expect("client creation response should be JSON");
    let client_id = created_client["clientId"]
        .as_str()
        .expect("created client should have an ID");

    let create_goal_response = client
        .post(format!("{base_url}/goal/forClient/{client_id}"))
        .json(&json!({
            "type": "EMOTIONAL",
            "description": "Build confidence in group settings"
        }))
        .send()
        .await
        .expect("goal creation request should reach the API");
    assert_eq!(create_goal_response.status(), reqwest::StatusCode::CREATED);
    let created_goal: Value = create_goal_response
        .json()
        .await
        .expect("goal creation response should be JSON");
    assert_eq!(created_goal["clientId"], client_id);
    assert!(created_goal["goalId"].as_str().is_some());
    assert_eq!(created_goal["type"], "EMOTIONAL");
    assert_eq!(
        created_goal["description"],
        "Build confidence in group settings"
    );

    for (period, score) in [("2026-01-01", 2), ("2026-02-01", 7)] {
        let score_response = client
            .post(format!("{base_url}/goal/score"))
            .json(&json!({
                "gboId": created_goal["goalId"],
                "period": period,
                "assessor": "School",
                "score": score
            }))
            .send()
            .await
            .expect("goal score submission should reach the API");
        assert!(score_response.status().is_success());
    }

    let progress_response = client
        .get(format!(
            "{base_url}/goal/{}/progress/School",
            created_goal["goalId"].as_str().unwrap()
        ))
        .send()
        .await
        .expect("goal progress request should reach the API");
    assert!(progress_response.status().is_success());
    let progress: Value = progress_response
        .json()
        .await
        .expect("goal progress response should be JSON");
    assert_eq!(progress["assessor"], "School");
    assert_eq!(progress["goal"], created_goal);
    assert_eq!(progress["firstScore"], 2);
    assert_eq!(progress["lastScore"], 7);

    let goals_response = client
        .get(format!("{base_url}/goal/forClient/{client_id}"))
        .send()
        .await
        .expect("client goals request should reach the API");
    assert!(goals_response.status().is_success());
    let goals: Value = goals_response
        .json()
        .await
        .expect("client goals response should be JSON");
    assert_eq!(goals.as_array().map(Vec::len), Some(1));
    assert_eq!(goals[0], created_goal);

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_upload_example_workbook_through_rest_api() {
    let filename = "Master Data Record 14.09.26 revised.xlsx";
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let client_id = upload_workbook(&client, &base_url, filename).await;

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

    let client_response = client
        .get(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("client-by-ID request should reach the API");
    assert!(client_response.status().is_success());
    let client_by_id: Value = client_response
        .json()
        .await
        .expect("client-by-ID response should be JSON");
    assert_eq!(&client_by_id, persisted_client);

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_file_7_sdq_progress_through_rest_api() {
    let filename = "Test File 7.xlsx";
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let client_id = upload_workbook(&client, &base_url, filename).await;

    let progress_response = client
        .get(format!("{base_url}/sdq/{client_id}/School/progress"))
        .send()
        .await
        .expect("SDQ progress request should reach the API");
    assert!(
        progress_response.status().is_success(),
        "SDQ progress request failed: {}",
        progress_response.text().await.unwrap()
    );
    let progress: Value = progress_response
        .json()
        .await
        .expect("SDQ progress response should be JSON");

    assert_eq!(progress["assessor"], "School");
    assert_eq!(
        progress["categoryProgress"],
        json!({
            "Emotional": {"first": 6, "last": 4, "delta": -2},
            "Peer": {"first": 3, "last": 4, "delta": 1},
            "Conduct": {"first": 6, "last": 3, "delta": -3},
            "HyperActivity": {"first": 6, "last": 4, "delta": -2},
            "ProSocial": {"first": 4, "last": 7, "delta": 3}
        })
    );
    assert_eq!(
        progress["postureProgress"],
        json!({
            "Internalising": {"first": 9, "last": 8, "delta": -1},
            "Externalising": {"first": 12, "last": 7, "delta": -5},
            "ProSocial": {"first": 4, "last": 7, "delta": 3}
        })
    );
    assert_eq!(
        progress["totalDifficulties"],
        json!({"first": 21, "last": 15, "delta": -6})
    );

    let periods_response = client
        .get(format!("{base_url}/reportingPeriod/forClient/{client_id}"))
        .send()
        .await
        .expect("reporting periods request should reach the API");
    assert!(periods_response.status().is_success());
    let periods: Value = periods_response
        .json()
        .await
        .expect("reporting periods response should be JSON");
    let period_id = periods[0]["periodId"]
        .as_str()
        .expect("uploaded reporting period should have an ID");

    let submission_response = client
        .get(format!("{base_url}/sdq/{period_id}/School"))
        .send()
        .await
        .expect("SDQ submission request should reach the API");
    assert!(submission_response.status().is_success());
    let submission: Value = submission_response
        .json()
        .await
        .expect("SDQ submission response should be JSON");
    let score = &submission["scores"][0];
    assert!(score["statement"].is_string());
    assert!(score["statement"]["key"].is_null());

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_create_and_list_reporting_periods_through_rest_api() {
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let create_client_response = client
        .post(format!("{base_url}/client"))
        .json(&json!({
            "codeName": "Reporting period API client",
            "ethnicity": "WHITE_BRITISH",
            "fundingSources": [],
            "interventions": [],
            "disabilityTypes": [],
            "aces": {}
        }))
        .send()
        .await
        .expect("client creation request should reach the API");
    assert!(create_client_response.status().is_success());
    let created_client: Value = create_client_response
        .json()
        .await
        .expect("client creation response should be JSON");
    let client_id = created_client["clientId"]
        .as_str()
        .expect("created client should have an ID");

    let create_period_response = client
        .post(format!("{base_url}/reportingPeriod/forClient/{client_id}"))
        .json(&json!({"period": "2026-09-01"}))
        .send()
        .await
        .expect("reporting period creation request should reach the API");
    assert_eq!(
        create_period_response.status(),
        reqwest::StatusCode::CREATED
    );
    let created_period: Value = create_period_response
        .json()
        .await
        .expect("reporting period creation response should be JSON");
    assert_eq!(created_period["clientId"], client_id);
    assert!(created_period["periodId"].as_str().is_some());
    assert_eq!(created_period["period"], "2026-09-01");

    let periods_response = client
        .get(format!("{base_url}/reportingPeriod/forClient/{client_id}"))
        .send()
        .await
        .expect("reporting periods request should reach the API");
    assert!(periods_response.status().is_success());
    let periods: Value = periods_response
        .json()
        .await
        .expect("reporting periods response should be JSON");
    assert_eq!(periods, json!([created_period]));

    let removed_legacy_route_response = client
        .get(format!("{base_url}/sdq/{client_id}/reportingPeriods"))
        .send()
        .await
        .expect("removed legacy route request should reach the API");
    assert!(!removed_legacy_route_response.status().is_success());

    let delete_period_response = client
        .delete(format!(
            "{base_url}/reportingPeriod/{}",
            created_period["periodId"].as_str().unwrap()
        ))
        .send()
        .await
        .expect("reporting period deletion request should reach the API");
    assert!(delete_period_response.status().is_success());

    let periods_response = client
        .get(format!("{base_url}/reportingPeriod/forClient/{client_id}"))
        .send()
        .await
        .expect("reporting periods request should reach the API");
    assert!(periods_response.status().is_success());
    let periods: Value = periods_response
        .json()
        .await
        .expect("reporting periods response should be JSON");
    assert_eq!(periods, json!([]));

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_record_sdq_response_through_rest_api() {
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();
    let create_client_response = client
        .post(format!("{base_url}/client"))
        .json(&json!({
            "codeName": "SDQ response API client",
            "ethnicity": "WHITE_BRITISH",
            "fundingSources": [],
            "interventions": [],
            "disabilityTypes": [],
            "aces": {}
        }))
        .send()
        .await
        .expect("client creation request should reach the API");
    assert!(create_client_response.status().is_success());
    let created_client: Value = create_client_response
        .json()
        .await
        .expect("client creation response should be JSON");
    let client_id = created_client["clientId"]
        .as_str()
        .expect("created client should have an ID");

    let create_period_response = client
        .post(format!("{base_url}/reportingPeriod/forClient/{client_id}"))
        .json(&json!({"period": "2026-09-01"}))
        .send()
        .await
        .expect("reporting period creation request should reach the API");
    assert_eq!(
        create_period_response.status(),
        reqwest::StatusCode::CREATED
    );
    let created_period: Value = create_period_response
        .json()
        .await
        .expect("reporting period creation response should be JSON");
    let period_id = created_period["periodId"]
        .as_str()
        .expect("created reporting period should have an ID");

    let scores = json!([
        {"statement": "CONSIDERATE", "score": 2},
        {"statement": "RESTLESS", "score": 1}
    ]);
    let record_response = client
        .post(format!("{base_url}/sdq/{period_id}/School"))
        .json(&json!({"scores": scores}))
        .send()
        .await
        .expect("SDQ response submission should reach the API");
    assert_eq!(record_response.status(), reqwest::StatusCode::CREATED);

    let get_response = client
        .get(format!("{base_url}/sdq/{period_id}/School"))
        .send()
        .await
        .expect("SDQ response retrieval should reach the API");
    assert!(get_response.status().is_success());
    let submission: Value = get_response
        .json()
        .await
        .expect("SDQ submission response should be JSON");
    assert_eq!(submission["periodId"], period_id);
    assert_eq!(submission["assessor"], "School");
    let scores = submission["scores"]
        .as_array()
        .expect("submission should contain scores");
    assert_eq!(scores.len(), 2);
    assert!(
        scores
            .iter()
            .any(|score| score == &json!({"statement": "CONSIDERATE", "score": 2}))
    );
    assert!(
        scores
            .iter()
            .any(|score| score == &json!({"statement": "RESTLESS", "score": 1}))
    );

    let delete_response = client
        .delete(format!("{base_url}/client/{client_id}"))
        .send()
        .await
        .expect("cleanup request should reach the API");
    assert!(delete_response.status().is_success());
    server.abort();
}

#[tokio::test]
async fn test_reference_response_includes_categories_and_statements() {
    let (base_url, server) = start_test_api().await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{base_url}/reference"))
        .send()
        .await
        .expect("reference request should reach the API");
    assert!(response.status().is_success());
    let reference: Value = response
        .json()
        .await
        .expect("reference response should be JSON");

    let categories = reference["categories"]
        .as_array()
        .expect("reference response should contain categories");
    assert!(!categories.is_empty());
    assert!(categories[0].get("category").is_some());
    assert!(categories[0].get("posture").is_some());

    let statements = reference["statements"]
        .as_array()
        .expect("reference response should contain statements");
    assert!(!statements.is_empty());
    assert!(statements[0].get("key").is_some());
    assert!(statements[0].get("category").is_some());
    assert!(statements[0].get("isTruePositive").is_some());

    server.abort();
}
