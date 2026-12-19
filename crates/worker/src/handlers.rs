use job_core::job::Job;
use job_storage::record_payment;
use sqlx::PgPool;

pub async fn execute_job(pool: &PgPool, job: &Job) -> Result<(), String> {
    match job.job_type.as_str() {
        "send_email" => send_email(job).await,
        "process_payment" => process_payment(pool, job).await,
        other => Err(format!("Unsupported job type: {other}")),
    }
}

pub async fn send_email(job: &Job) -> Result<(), String> {
    let recipient = job
        .payload
        .get("to")
        .and_then(|value| value.as_str())
        .ok_or("Missing recipient in email payload")?;

    println!("Sending email to {}", recipient);

    // Simulate email processing
    tokio::time::sleep(tokio::time::Duration::from_secs(45)).await;

    println!("Email sent successfully!");

    Ok(())
}

pub async fn process_payment(pool: &PgPool, job: &Job) -> Result<(), String> {
    let idempotency_key = job
        .payload
        .get("idempotency_key")
        .and_then(|value| value.as_str())
        .ok_or("Missing idempotency key")?;

    let order_id = job
        .payload
        .get("order_id")
        .and_then(|value| value.as_str())
        .ok_or("Missing oredr id")?;

    let amount = job
        .payload
        .get("amount")
        .and_then(|value| value.as_f64())
        .ok_or("Missing amount")?;

    let payment_id = record_payment(pool, idempotency_key, order_id, amount)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Idempotency key reused with different payment details")?;

    println!("Payment recorded: {}", payment_id);

    Ok(())
}
