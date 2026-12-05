use job_core::job::{JobId, NewJob};
use job_storage::job::{get_job_by_id, insert_job};
use serde_json::json;
use sqlx::PgPool;
use sqlx::types::Uuid;

#[sqlx::test(migrations = "./migrations")]
async fn test_insert_job(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        3,
    );

    let job_id = insert_job(&pool, &new_job)
        .await
        .expect("Failed to insert job");

    assert_ne!(job_id.as_uuid(), Uuid::nil());

    let row = sqlx::query!(
        "SELECT job_type, status, attempts, max_attempts FROM jobs WHERE id = $1",
        job_id.as_uuid()
    )
    .fetch_one(&pool)
    .await
    .expect("Inserted job not found");

    assert_eq!(row.job_type, "SEND_EMAIL");
    assert_eq!(row.status, "PENDING");
    assert_eq!(row.attempts, 0);
    assert_eq!(row.max_attempts, 3);

    pool.close().await;
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_job_by_id(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        3,
    );

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    let job = get_job_by_id(&pool, &job_id).await.unwrap().unwrap();

    assert_eq!(job.get_job_id().as_uuid(), job_id.as_uuid());
    assert_eq!(job.get_job_type(), "SEND_EMAIL");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_nonexistent_job(pool: PgPool) {
    let id = JobId::new();

    let result = get_job_by_id(&pool, &id).await.unwrap();

    assert!(result.is_none());

    pool.close().await;
}
