use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(sqlx::Type, Debug, PartialEq, Serialize)]
#[sqlx(type_name = "text", rename_all = "UPPERCASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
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
    pub job_type: String,
    pub payload: Value,
    pub max_attempts: u32,
}

#[derive(sqlx::FromRow)]
pub struct Job {
    pub id: JobId,
    pub job_type: String,
    pub payload: Value,
    pub status: JobStatus,
    pub attempts: i32,
    pub max_attempts: i32,
    pub available_at: DateTime<Utc>,
    pub locked_by: Option<String>,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl JobId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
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
}
