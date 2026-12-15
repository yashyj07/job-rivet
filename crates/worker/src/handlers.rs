use job_core::job::Job;

pub async fn execute_job(job: &Job) -> Result<(), String> {
    match job.job_type.as_str() {
        "send_email" => send_email(job).await,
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
