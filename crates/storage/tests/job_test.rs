use job_core::job::{JobId, JobStatus, NewJob};
use job_storage::job::{
    claim_next_job, get_job_by_id, get_jobs_by_status, insert_job, mark_job_failed,
    mark_job_succeeded,
};
use serde_json::json;
use sqlx::PgPool;
use sqlx::types::{Uuid, chrono};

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

    assert_eq!(job.get_id().as_uuid(), job_id.as_uuid());
    assert_eq!(job.get_type(), "SEND_EMAIL");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_nonexistent_job(pool: PgPool) {
    let id = JobId::new();

    let result = get_job_by_id(&pool, &id).await.unwrap();

    assert!(result.is_none());

    pool.close().await;
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_jobs_by_status(pool: PgPool) {
    let jobs = vec![
        NewJob::new(
            "SEND_EMAIL".to_string(),
            json!({"to": "user1@example.com"}),
            3,
        ),
        NewJob::new("GENERATE_REPORT".to_string(), json!({"report_id": 1}), 3),
        NewJob::new(
            "SEND_EMAIL".to_string(),
            json!({"to": "test@example.com"}),
            3,
        ),
    ];

    for job in &jobs {
        insert_job(&pool, job).await.unwrap();
    }

    let result = get_jobs_by_status(&pool, JobStatus::Pending, 10)
        .await
        .unwrap();

    assert_eq!(result.len(), 3);

    assert!(
        result
            .iter()
            .all(|job| job.get_status() == &JobStatus::Pending)
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn test_claim_next_job(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        3,
    );

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    let claimed_job = claim_next_job(&pool, "worker-1", 60)
        .await
        .unwrap()
        .expect("Job should be claimed");

    assert_eq!(claimed_job.get_id().as_uuid(), job_id.as_uuid());
    assert!(matches!(claimed_job.get_status(), JobStatus::Running));
    assert_eq!(claimed_job.get_attempts(), 1);
    assert_eq!(claimed_job.get_locked_by(), Some("worker-1"));
    assert!(claimed_job.get_locked_until().is_some());

    let second_claim = claim_next_job(&pool, "worker-2", 60).await.unwrap();

    assert!(second_claim.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_mark_job_succeeded(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        3,
    );

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    // Claim the job first.
    let claimed_job = claim_next_job(&pool, "worker-1", 60)
        .await
        .unwrap()
        .expect("Job should be claimed");

    assert_eq!(claimed_job.get_id().as_uuid(), job_id.as_uuid());

    // Mark it successful.
    let updated = mark_job_succeeded(&pool, &job_id, "worker-1")
        .await
        .unwrap();

    assert!(updated);

    // Verify final state.
    let job = get_job_by_id(&pool, &job_id).await.unwrap().unwrap();

    assert!(matches!(job.get_status(), JobStatus::Succeeded));
    assert!(job.get_completed_at().is_some());
    assert!(job.get_locked_by().is_none());
    assert!(job.get_locked_until().is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_mark_job_failed_with_retry(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        3,
    );

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    claim_next_job(&pool, "worker-1", 60)
        .await
        .unwrap()
        .expect("Job should be claimed");

    let updated = mark_job_failed(&pool, &job_id, "worker-1", "SMTP unavailable", 30)
        .await
        .unwrap();

    assert!(updated);

    let job = get_job_by_id(&pool, &job_id).await.unwrap().unwrap();

    assert!(matches!(job.get_status(), JobStatus::Pending));
    assert_eq!(job.get_last_error(), Some("SMTP unavailable"));
    assert!(job.get_locked_by().is_none());
    assert!(job.get_locked_until().is_none());
    assert!(job.get_available_at() > chrono::Utc::now());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_mark_job_failed_after_max_attempts(pool: PgPool) {
    let new_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({
            "to": "test@example.com"
        }),
        1,
    );

    let job_id = insert_job(&pool, &new_job).await.unwrap();

    claim_next_job(&pool, "worker-1", 60)
        .await
        .unwrap()
        .expect("Job should be claimed");

    let updated = mark_job_failed(&pool, &job_id, "worker-1", "SMTP unavailable", 30)
        .await
        .unwrap();

    assert!(updated);

    let job = get_job_by_id(&pool, &job_id).await.unwrap().unwrap();

    assert!(matches!(job.get_status(), JobStatus::Failed));
    assert_eq!(job.get_attempts(), 1);
    assert!(job.get_completed_at().is_some());
    assert_eq!(job.get_last_error().as_deref(), Some("SMTP unavailable"));
    assert!(job.get_locked_by().is_none());
    assert!(job.get_locked_until().is_none());
}
