use std::time::Duration;

use job_storage::job::{claim_next_job, mark_job_failed, mark_job_succeeded, recover_expired_jobs};
use sqlx::PgPool;
use tokio::time::sleep;

use crate::handlers;

pub async fn run_worker(pool: PgPool) {
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();

    tokio::spawn(async move {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to listen for Ctrl+C");

        println!("Shutdown signal received.");

        let _ = shutdown_tx.send(());
    });

    let worker_id = "worker_1";

    loop {
        let recovered = recover_expired_jobs(&pool)
            .await
            .expect("Failed to recover expired jobs");

        if recovered > 0 {
            println!("Recovered {} expired jobs", recovered);
        }

        let job = tokio::select! {
            _ = &mut shutdown_rx => {
                println!("Stopping worker...");
                break;
            }

            result = claim_next_job(&pool, worker_id, 30) => {
                result.expect("Failed to claim a job")
            }
        };

        match job {
            Some(job) => match handlers::execute_job(&job).await {
                Ok(()) => {
                    mark_job_succeeded(&pool, &job.id, worker_id)
                        .await
                        .expect("Failed to mark job as succeeded.");

                    println!("Job execution completed.")
                }
                Err(error) => {
                    mark_job_failed(&pool, &job.id, worker_id, &error, 5)
                        .await
                        .expect("Failed to mark job as failed.");
                    println!("Job execution failed: {}", error)
                }
            },
            None => sleep(Duration::from_secs(2)).await,
        }
    }
}
