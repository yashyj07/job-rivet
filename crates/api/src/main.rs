mod dto;
mod errors;
mod handlers;
mod state;

use axum::{
    Router,
    routing::{get, post},
};
use job_storage::create_pool;

use crate::{
    handlers::{create_job, get_job, health, root},
    state::AppState,
};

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
        .route("/jobs", post(create_job))
        .route("/health", get(health))
        .route("/jobs/{id}", get(get_job))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap()
}
