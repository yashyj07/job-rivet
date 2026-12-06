use job_core::job::{JobId, JobStatus, NewJob};
use job_storage::job::{
    claim_next_job, get_job_by_id, get_jobs_by_status, insert_job, mark_job_failed,
    mark_job_succeeded, recover_expired_jobs,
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

#[sqlx::test(migrations = "./migrations")]
async fn test_recover_expired_jobs(pool: PgPool) {
    // 1. Job with retries left (max_attempts = 2) -> should reset to PENDING
    let retriable_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({ "to": "retry@example.com" }),
        2,
    );
    let retriable_id = insert_job(&pool, &retriable_job).await.unwrap();

    // 2. Job with no retries left (max_attempts = 1) -> should be marked FAILED
    let exhausted_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({ "to": "fail@example.com" }),
        1,
    );
    let exhausted_id = insert_job(&pool, &exhausted_job).await.unwrap();

    // 3. Active job that has NOT expired yet -> should remain RUNNING
    let active_job = NewJob::new(
        "SEND_EMAIL".to_string(),
        json!({ "to": "active@example.com" }),
        2,
    );
    let active_id = insert_job(&pool, &active_job).await.unwrap();

    // Claim all three jobs (assuming FIFO order by id)
    // Pass negative/0 lease duration so the first two expire immediately, and 60s for the active one
    claim_next_job(&pool, "worker-1", -10)
        .await
        .unwrap()
        .expect("Retriable job should be claimed");

    claim_next_job(&pool, "worker-2", -10)
        .await
        .unwrap()
        .expect("Exhausted job should be claimed");

    claim_next_job(&pool, "worker-3", 60)
        .await
        .unwrap()
        .expect("Active job should be claimed");

    // Run recovery
    let recovered_count = recover_expired_jobs(&pool).await.unwrap();
    assert_eq!(recovered_count, 2);

    // Verify 1: Retriable job is back to PENDING
    let job1 = get_job_by_id(&pool, &retriable_id).await.unwrap().unwrap();
    assert!(matches!(job1.get_status(), JobStatus::Pending));
    assert_eq!(job1.get_attempts(), 1);
    assert!(job1.get_completed_at().is_none());
    assert_eq!(
        job1.get_last_error().as_deref(),
        Some("Job lease expired (worker timeout)")
    );
    assert!(job1.get_locked_by().is_none());
    assert!(job1.get_locked_until().is_none());

    // Verify 2: Exhausted job is marked FAILED with completed_at populated
    let job2 = get_job_by_id(&pool, &exhausted_id).await.unwrap().unwrap();
    assert!(matches!(job2.get_status(), JobStatus::Failed));
    assert_eq!(job2.get_attempts(), 1);
    assert!(job2.get_completed_at().is_some());
    assert_eq!(
        job2.get_last_error().as_deref(),
        Some("Job lease expired (worker timeout)")
    );
    assert!(job2.get_locked_by().is_none());
    assert!(job2.get_locked_until().is_none());

    // Verify 3: Non-expired job is completely untouched
    let job3 = get_job_by_id(&pool, &active_id).await.unwrap().unwrap();
    assert!(matches!(job3.get_status(), JobStatus::Running));
    assert_eq!(job3.get_attempts(), 1);
    assert!(job3.get_completed_at().is_none());
    assert!(job3.get_last_error().is_none());
    assert_eq!(job3.get_locked_by().as_deref(), Some("worker-3"));
    assert!(job3.get_locked_until().is_some());
}
