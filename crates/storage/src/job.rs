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
    .bind(&new_job.job_type)
    .bind(&new_job.payload)
    .bind(new_job.max_attempts as i32)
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
    sqlx::query_as(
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

pub async fn claim_next_job(
    pool: &PgPool,
    worker_id: &str,
    lease_seconds: i32,
) -> Result<Option<Job>, sqlx::Error> {
    sqlx::query_as(
        r#"
            WITH next_job AS (
                SELECT id
                FROM jobs
                WHERE status = 'PENDING'
                  AND available_at <= NOW()
                  AND attempts < max_attempts
                ORDER BY available_at ASC, id ASC
                LIMIT 1
                FOR UPDATE SKIP LOCKED
            )
            UPDATE jobs
            SET
                status = 'RUNNING',
                attempts = attempts + 1,
                locked_by = $1,
                locked_until = NOW() + make_interval(secs => $2),
                started_at = COALESCE(started_at, NOW()),
                updated_at = NOW()
            FROM next_job
            WHERE jobs.id = next_job.id
            RETURNING
                jobs.id,
                jobs.job_type,
                jobs.payload,
                jobs.status,
                jobs.attempts,
                jobs.max_attempts,
                jobs.available_at,
                jobs.locked_by,
                jobs.locked_until,
                jobs.last_error,
                jobs.created_at,
                jobs.updated_at,
                jobs.started_at,
                jobs.completed_at;
        "#,
    )
    .bind(worker_id)
    .bind(lease_seconds)
    .fetch_optional(pool)
    .await
}

pub async fn mark_job_succeeded(
    pool: &PgPool,
    job_id: &JobId,
    worker_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
            UPDATE jobs
            SET
                status = 'SUCCEEDED',
                locked_by = NULL,
                locked_until = NULL,
                updated_at = NOW(),
                completed_at = NOW()
            WHERE id = $1
            AND locked_by = $2
            AND status = 'RUNNING'
        "#,
    )
    .bind(job_id)
    .bind(worker_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() == 1)
}

pub async fn mark_job_failed(
    pool: &PgPool,
    job_id: &JobId,
    worker_id: &str,
    error: &str,
    retry_delay_seconds: i32,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
            UPDATE jobs
            SET
                status = CASE
                    WHEN attempts < max_attempts THEN 'PENDING'
                    ELSE 'FAILED'
                END,
                available_at = CASE
                    WHEN attempts < max_attempts THEN NOW() + make_interval(secs => $3)
                    ELSE available_at
                END,
                last_error = $4,
                locked_by = NULL,
                locked_until = NULL,
                updated_at = NOW(),
                completed_at = CASE
                    WHEN attempts < max_attempts THEN NULL
                    ELSE NOW()
                END
            WHERE id = $1
                AND locked_by = $2
                AND status = 'RUNNING'

        "#,
    )
    .bind(job_id)
    .bind(worker_id)
    .bind(retry_delay_seconds)
    .bind(error)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() == 1)
}

pub async fn recover_expired_jobs(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        UPDATE jobs
        SET
            status = CASE
                WHEN attempts < max_attempts THEN 'PENDING'
                ELSE 'FAILED'
            END,
            completed_at = CASE
                WHEN attempts < max_attempts THEN NULL
                ELSE NOW()
            END,
            locked_by = NULL,
            locked_until = NULL,
            last_error = COALESCE(last_error, 'Job lease expired (worker timeout)'),
            updated_at = NOW()
        WHERE status = 'RUNNING'
          AND (locked_until IS NULL OR locked_until < NOW())
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn renew_job_lease(
    pool: &PgPool,
    job_id: &JobId,
    worker_id: &str,
    lease_seconds: i32,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
            UPDATE jobs
            SET
                locked_until = NOW() + make_interval(secs => $3),
                updated_at = NOW()
            WHERE
                id = $1
                AND status = 'RUNNING'
                AND locked_by = $2
                AND locked_until > NOW()
        "#,
    )
    .bind(job_id)
    .bind(worker_id)
    .bind(lease_seconds)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() == 1)
}
