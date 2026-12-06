mod state;

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use job_storage::create_pool;
use serde::Deserialize;

use crate::state::AppState;

#[derive(Deserialize)]
struct CreatJobRequest {
    job_type: String,
    payload: serde_json::Value,
    max_attempts: u32,
}

async fn health(State(state): State<AppState>) -> String {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => "API and database are healthy".to_string(),
        Err(_) => "Database connection failed".to_string(),
    }
}

async fn create_job(Json(request): Json<CreatJobRequest>) -> String {
    format!("Received job: {}\n", request.job_type)
}

async fn get_job(Path(id): Path<String>) -> String {
    format!("Requested job id: {id}")
}

async fn root() -> &'static str {
    "JobRivet API is running!"
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db = create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    let state = AppState { db };

    let app = Router::new()
        .route("/", get(root))
        .route("/jobs/{id}", get(get_job))
        .route("/jobs", post(create_job))
        .route("/health", get(health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap()
}
