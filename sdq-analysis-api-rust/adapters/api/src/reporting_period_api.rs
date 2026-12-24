use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get},
};
use chrono::NaiveDate;
use sdq_model::ReportingPeriod;
use uuid::Uuid;

use crate::{api_error::AppError, build_api::AppState};

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateReportingPeriodDTO {
    period: NaiveDate,
}

async fn get_for_client(
    State(state): State<AppState>,
    Path(client_id): Path<Uuid>,
) -> Result<Json<Vec<ReportingPeriod>>, AppError> {
    state
        .reporting_period_service
        .get_for_client(&client_id)
        .await
        .map(Json)
        .map_err(AppError::Sdq)
}

async fn create_for_client(
    State(state): State<AppState>,
    Path(client_id): Path<Uuid>,
    Json(CreateReportingPeriodDTO { period }): Json<CreateReportingPeriodDTO>,
) -> Result<(StatusCode, Json<ReportingPeriod>), AppError> {
    let period_id = Uuid::new_v4();
    state
        .reporting_period_service
        .save(ReportingPeriod {
            client_id,
            period_id,
            period,
        })
        .await
        .map_err(AppError::Sdq)?;

    Ok((
        StatusCode::CREATED,
        Json(ReportingPeriod {
            client_id,
            period_id,
            period,
        }),
    ))
}

async fn delete_by_id(
    State(state): State<AppState>,
    Path(period_id): Path<Uuid>,
) -> Result<(), AppError> {
    state
        .reporting_period_service
        .delete_by_id(&period_id)
        .await
        .map_err(AppError::Sdq)
}

pub fn build_reporting_period_api() -> Router<AppState> {
    Router::new()
        .route(
            "/forClient/{client_id}",
            get(get_for_client).post(create_for_client),
        )
        .route("/{period_id}", delete(delete_by_id))
}
