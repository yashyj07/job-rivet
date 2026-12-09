use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use job_api::{create_router, state::AppState};
use job_core::job::NewJob;
use job_storage::job::insert_job;
use sqlx::PgPool;
use tower::ServiceExt;

fn test_app(pool: PgPool) -> axum::Router {
    create_router(AppState { db: pool })
}

// 1. Health endpoint
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_health_endpoint(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(body.to_vec()).unwrap();

    assert_eq!(body, "API and database are healthy");
}

// 2. Create job successfully
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_create_job(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/jobs")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "job_type": "send_email",
                        "payload": {"to": "user@example.com"},
                        "max_attempts": 3
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json["id"].is_string());
    assert_eq!(json["status"], "PENDING");
}

// 3. Reject empty job type
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_create_job_empty_job_type(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/jobs")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "job_type": "",
                        "payload": {},
                        "max_attempts": 3
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// 4. Reject zero max_attempts
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_create_job_zero_max_attempts(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/jobs")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "job_type": "send_email",
                        "payload": {},
                        "max_attempts": 0
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// 5. Missing required JSON field
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_create_job_missing_field(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/jobs")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "payload": {},
                        "max_attempts": 3
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

// 6. Retrieve existing job
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_get_existing_job(pool: PgPool) {
    let new_job = NewJob {
        job_type: "send_email".to_string(),
        payload: serde_json::json!({"to": "user@example.com"}),
        max_attempts: 3,
    };

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/jobs/{}", job_id.as_uuid()))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

// 7. Reject invalid UUID
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_get_job_invalid_id(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/jobs/not-a-valid-uuid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// 8. Job doesn't exist
#[sqlx::test(migrations = "../storage/migrations")]
async fn test_get_nonexistent_job(pool: PgPool) {
    let app = test_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/jobs/00000000-0000-0000-0000-000000000001")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
