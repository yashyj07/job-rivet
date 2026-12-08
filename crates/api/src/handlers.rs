use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use job_core::job::{JobId, NewJob};
use job_storage::job::{get_job_by_id, insert_job};
use serde::Deserialize;
use serde_json::Value;
use sqlx::types::Uuid;

use crate::{dto::JobResponse, errors::AppError, state::AppState};

#[derive(Deserialize)]
pub struct CreatJobRequest {
    job_type: String,
    payload: serde_json::Value,
    max_attempts: u32,
}

pub async fn health(State(state): State<AppState>) -> String {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => "API and database are healthy".to_string(),
        Err(_) => "Database connection failed".to_string(),
    }
}

pub async fn root() -> &'static str {
    "JobRivet API is running!"
}

pub async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<CreatJobRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if request.job_type.trim().is_empty() {
        return Err(AppError::InvalidRequest("Job type cannot be empty"));
    }

    if request.max_attempts == 0 {
        return Err(AppError::InvalidRequest(
            "Max attempts must be greater than zero",
        ));
    }

    let new_job = NewJob::new(request.job_type, request.payload, request.max_attempts);

    let job_id = insert_job(&state.db, &new_job).await?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": job_id.as_uuid(),
            "status": "PENDING"
        })),
    ))
}

pub async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<JobResponse>), AppError> {
    let uuid = Uuid::parse_str(&id)?;

    let job = get_job_by_id(&state.db, &JobId::from_uuid(uuid))
        .await?
        .ok_or(AppError::NotFound)?;

    Ok((StatusCode::OK, Json(JobResponse::from(job))))
}
