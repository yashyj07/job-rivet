use std::time::Duration;

use job_storage::job::claim_next_job;
use sqlx::PgPool;
use tokio::time::sleep;

pub async fn run_worker(pool: PgPool) {
    let worker_id = "worker_1";

    loop {
        let job = claim_next_job(&pool, worker_id, 30)
            .await
            .expect("Failed to claim a job");

        match job {
            Some(job) => println!("Claimed job: {}", job.id.as_uuid()),
            None => sleep(Duration::from_secs(2)).await,
        }
    }
}
