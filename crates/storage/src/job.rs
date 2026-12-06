use std::result;

use job_core::job::{Job, JobId, JobStatus, NewJob};
use sqlx::PgPool;

pub async fn insert_job(pool: &PgPool, new_job: &NewJob) -> Result<JobId, sqlx::Error> {
    let job_id = JobId::new();

    sqlx::query(
        r#"INSERT INTO
            jobs (id, job_type, payload, max_attempts)
            VALUES ($1, $2, $3, $4)"#,
    )
    .bind(job_id.as_uuid())
    .bind(new_job.get_job_type())
    .bind(new_job.get_payload())
    .bind(new_job.get_max_attempts() as i32)
    .execute(pool)
    .await?;

    Ok(job_id)
}

pub async fn get_job_by_id(pool: &PgPool, job_id: &JobId) -> Result<Option<Job>, sqlx::Error> {
    sqlx::query_as::<_, Job>(
        r#"
            SELECT
                id,
                job_type,
                payload,
                status,
                attempts,
                max_attempts,
                available_at,
                locked_by,
                locked_until,
                last_error,
                created_at,
                updated_at,
                started_at,
                completed_at
            FROM jobs
            WHERE id = $1
            LIMIT 1
        "#,
    )
    .bind(job_id.as_uuid())
    .fetch_optional(pool)
    .await
}

pub async fn get_jobs_by_status(
    pool: &PgPool,
    job_status: JobStatus,
    limit: i64,
) -> Result<Vec<Job>, sqlx::Error> {
    sqlx::query_as::<_, Job>(
        r#"
            SELECT
                id,
                job_type,
                payload,
                status,
                attempts,
                max_attempts,
                available_at,
                locked_by,
                locked_until,
                last_error,
                created_at,
                updated_at,
                started_at,
                completed_at
            FROM jobs
            WHERE status = $1
            ORDER BY id ASC
            LIMIT $2
        "#,
    )
    .bind(job_status)
    .bind(limit)
    .fetch_all(pool)
    .await
}
