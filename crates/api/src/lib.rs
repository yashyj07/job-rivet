mod dto;
mod errors;
mod handlers;
pub mod state;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    handlers::{create_job, get_job, health, root},
    state::AppState,
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/jobs", post(create_job))
        .route("/health", get(health))
        .route("/jobs/{id}", get(get_job))
        .with_state(state)
}
