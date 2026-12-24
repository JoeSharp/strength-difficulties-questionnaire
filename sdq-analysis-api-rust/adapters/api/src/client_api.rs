use std::collections::HashMap;
use std::str::FromStr;

use axum::extract::Path;
use axum::{Json, extract::State};
use axum::{Router, routing::get, routing::post};
use chrono::NaiveDate;
use sdq_model::{
    AceType, CareExperience, Council, DemographicField, DemographicFilter, DemographicReport,
    DisabilityStatus, DisabilityType, EnglishAsAdditionalLanguage, Ethnicity, FundingSource,
    Gender, Intervention, SdqClient,
};
use uuid::Uuid;

use crate::api_error::AppError;
use crate::build_api::AppState;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClientQueryDTO {
    pub partial_name: Option<String>,
    pub filters: Vec<DemographicFilter>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateClientDTO {
    code_name: Option<String>,
    date_of_birth: Option<NaiveDate>,
    gender: Option<Gender>,
    council: Option<Council>,
    ethnicity: Option<Ethnicity>,
    eal: Option<EnglishAsAdditionalLanguage>,
    disability_status: Option<DisabilityStatus>,
    care_experience: Option<CareExperience>,
    #[serde(default)]
    funding_sources: Vec<FundingSource>,
    #[serde(default)]
    interventions: Vec<Intervention>,
    #[serde(default)]
    disability_types: Vec<DisabilityType>,
    #[serde(default)]
    aces: HashMap<AceType, i32>,
}

impl From<CreateClientDTO> for SdqClient {
    fn from(client: CreateClientDTO) -> Self {
        SdqClient {
            client_id: Uuid::new_v4(),
            code_name: client.code_name,
            date_of_birth: client.date_of_birth,
            submitted_at: None,
            gender: client.gender,
            council: client.council,
            ethnicity: client.ethnicity,
            eal: client.eal,
            disability_status: client.disability_status,
            care_experience: client.care_experience,
            funding_sources: client.funding_sources,
            interventions: client.interventions,
            disability_types: client.disability_types,
            aces: client.aces,
        }
    }
}

async fn get_demographic_report(
    State(state): State<AppState>,
    Path(demo): Path<String>,
) -> Result<Json<DemographicReport>, AppError> {
    if let Ok(demographic) = DemographicField::from_str(&demo) {
        state
            .client_service
            .get_demographic_report(demographic)
            .await
            .map(Json)
            .map_err(|e| AppError::Sdq(e))
    } else {
        tracing::error!("Invalid demographic field: {}", demo);
        Err(AppError::Value(demo))
    }
}

async fn get_clients(State(state): State<AppState>) -> Result<Json<Vec<SdqClient>>, AppError> {
    state
        .client_service
        .get_clients()
        .await
        .map(Json)
        .map_err(|e| AppError::Sdq(e))
}

async fn get_client_by_id(
    State(state): State<AppState>,
    Path(client_id): Path<Uuid>,
) -> Result<Json<SdqClient>, AppError> {
    state
        .client_service
        .get_client_by_id(&client_id)
        .await
        .map(Json)
        .map_err(AppError::Sdq)
}

async fn create_client(
    State(state): State<AppState>,
    Json(client): Json<CreateClientDTO>,
) -> Result<Json<SdqClient>, AppError> {
    state
        .client_service
        .create_client(client.into())
        .await
        .map(Json)
        .map_err(AppError::Sdq)
}

async fn update_client(
    State(state): State<AppState>,
    Json(client): Json<SdqClient>,
) -> Result<Json<SdqClient>, AppError> {
    state
        .client_service
        .update_client(client)
        .await
        .map(Json)
        .map_err(AppError::Sdq)
}

async fn search_clients(
    State(state): State<AppState>,
    Json(ClientQueryDTO {
        partial_name,
        filters,
    }): Json<ClientQueryDTO>,
) -> Result<Json<Vec<SdqClient>>, AppError> {
    state
        .client_service
        .search_clients(partial_name, &filters)
        .await
        .map(Json)
        .map_err(|e| AppError::Sdq(e))
}

async fn delete_client(
    State(state): State<AppState>,
    Path(client_id): Path<Uuid>,
) -> Result<(), AppError> {
    state
        .client_service
        .delete_client(&client_id)
        .await
        .map_err(AppError::Sdq)
}

async fn delete_all_clients(State(state): State<AppState>) -> Result<(), AppError> {
    state
        .client_service
        .delete_all_clients()
        .await
        .map_err(AppError::Sdq)
}

pub fn build_client_api() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(get_clients)
                .post(create_client)
                .put(update_client)
                .delete(delete_all_clients),
        )
        .route("/{client_id}", get(get_client_by_id).delete(delete_client))
        .route("/search", post(search_clients))
        .route(
            "/demographic_report/{demographic}",
            get(get_demographic_report),
        )
}
