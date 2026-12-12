use std::time::Duration;

use job_core::job::Job;
use job_storage::job::{claim_next_job, mark_job_failed, mark_job_succeeded, recover_expired_jobs};
use sqlx::{PgPool, types::uuid};
use tokio::task::JoinSet;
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

    let mut tasks: JoinSet<()> = JoinSet::new();
    const MAX_CONCURRENT_JOBS: usize = 3;
    let worker_id = uuid::Uuid::now_v7().to_string();

    loop {
        if tasks.len() >= MAX_CONCURRENT_JOBS {
            tokio::select! {
                result = tasks.join_next() => {
                    if let Some(Err(error)) = result {
                        tracing::error!("Task execution failed: {}", error);
                    }
                }
                _ = &mut shutdown_rx => {
                    println!("Stopping worker...");
                    break;
                }
            }

            continue;
        }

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

            result = claim_next_job(&pool, &worker_id, 30) => {
                result.expect("Failed to claim a job")
            }
        };

        match job {
            Some(job) => {
                let pool = pool.clone();
                let worker_id = worker_id.clone();

                tasks.spawn(async move { process_job(pool, job, worker_id).await });
            }
            None => sleep(Duration::from_secs(2)).await,
        }
    }
}

async fn process_job(pool: PgPool, job: Job, worker_id: String) {
    match handlers::execute_job(&job).await {
        Ok(()) => {
            match mark_job_succeeded(&pool, &job.id, &worker_id).await {
                Ok(true) => println!("Job completed successfully"),
                Ok(false) => println!("Could not mark job as succeeded"),
                Err(db_error) => eprintln!("Failed to update job: {}", db_error),
            }

            println!("Job execution completed.")
        }
        Err(error) => {
            match mark_job_failed(&pool, &job.id, &worker_id, &error, 5).await {
                Ok(true) => println!("Job execution failed: {error}"),
                Ok(false) => println!("Could not mark job as failed"),
                Err(db_error) => eprintln!("Failed to update job: {db_error}"),
            }

            println!("Job execution failed: {}", error)
        }
    }
}
