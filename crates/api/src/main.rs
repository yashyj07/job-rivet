use job_storage::{self, create_pool};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;

    let pool = create_pool(&database_url).await?;

    sqlx::query("SELECT 1").execute(&pool).await?;

    println!("Database connection successful!");

    Ok(())
}
