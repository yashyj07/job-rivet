use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

#[derive(sqlx::Type, Debug, PartialEq)]
#[sqlx(type_name = "text", rename_all = "UPPERCASE")]
pub enum JobStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
}

#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct JobId(Uuid);

pub struct NewJob {
    job_type: String,
    payload: Value,
    max_attempts: u32,
}

#[derive(sqlx::FromRow)]
pub struct Job {
    id: JobId,
    job_type: String,
    payload: Value,
    status: JobStatus,
    attempts: i32,
    max_attempts: i32,
    available_at: DateTime<Utc>,
    locked_by: Option<String>,
    locked_until: Option<DateTime<Utc>>,
    last_error: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
}

impl JobId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl NewJob {
    pub fn new(job_type: String, payload: Value, max_attempts: u32) -> Self {
        Self {
            job_type,
            payload,
            max_attempts,
        }
    }

    pub fn get_job_type(&self) -> &str {
        &self.job_type
    }

    pub fn get_payload(&self) -> &Value {
        &self.payload
    }

    pub fn get_max_attempts(&self) -> u32 {
        self.max_attempts
    }
}

impl Job {
    pub fn get_id(&self) -> &JobId {
        &self.id
    }

    pub fn get_type(&self) -> &str {
        &self.job_type
    }

    pub fn get_status(&self) -> &JobStatus {
        &self.status
    }

    pub fn get_attempts(&self) -> i32 {
        self.attempts
    }

    pub fn get_locked_by(&self) -> Option<&str> {
        self.locked_by.as_deref()
    }

    pub fn get_locked_until(&self) -> Option<DateTime<Utc>> {
        self.locked_until
    }
    pub fn get_completed_at(&self) -> Option<DateTime<Utc>> {
        self.completed_at
    }

    pub fn get_available_at(&self) -> DateTime<Utc> {
        self.available_at
    }

    pub fn get_last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}
