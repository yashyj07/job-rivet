use axum::{Json, extract::State, http::StatusCode};
use job_core::job::NewJob;
use job_storage::job::insert_job;
use serde::Deserialize;
use serde_json::Value;

use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> String {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => "API and database are healthy".to_string(),
        Err(_) => "Database connection failed".to_string(),
    }
}

pub async fn root() -> &'static str {
    "JobRivet API is running!"
}

#[derive(Deserialize)]
pub struct CreatJobRequest {
    job_type: String,
    payload: serde_json::Value,
    max_attempts: u32,
}

pub async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<CreatJobRequest>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    let new_job = NewJob::new(request.job_type, request.payload, request.max_attempts);

    let job_id = insert_job(&state.db, &new_job)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": job_id.as_uuid(),
            "status": "PENDING"
        })),
    ))
}
