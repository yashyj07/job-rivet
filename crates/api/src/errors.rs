use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sqlx::types::uuid;

pub enum AppError {
    InvalidId,
    NotFound,
    Database(sqlx::Error),
    InvalidRequest(&'static str),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status_code, message) = match self {
            AppError::InvalidId => (StatusCode::BAD_REQUEST, "Invalid Job ID"),
            AppError::NotFound => (StatusCode::NOT_FOUND, "No job found for this job id"),
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error")
            }
            AppError::InvalidRequest(message) => (StatusCode::BAD_REQUEST, message),
        };

        (status_code, Json(serde_json::json!({"error": message}))).into_response()
    }
}

impl From<uuid::Error> for AppError {
    fn from(_: uuid::Error) -> Self {
        AppError::InvalidId
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}
