mod handlers;
mod worker;

use job_storage::create_pool;

use crate::worker::run_worker;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let db = create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("JobRivet worker started!");

    run_worker(db).await;
}
