use job_storage::record_payment;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn test_record_payment(pool: PgPool) {
    let result = record_payment(&pool, "order-123-payment", "order-123", 500.0)
        .await
        .unwrap();

    assert!(result.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_duplicate_payment_returns_same_id(pool: PgPool) {
    let first = record_payment(&pool, "order-123-payment", "order-123", 500.0)
        .await
        .unwrap()
        .unwrap();

    let second = record_payment(&pool, "order-123-payment", "order-123", 500.0)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(first, second);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_idempotency_key_conflict(pool: PgPool) {
    let first = record_payment(&pool, "order-123-payment", "order-123", 500.0)
        .await
        .unwrap();

    let second = record_payment(&pool, "order-123-payment", "order-456", 900.0)
        .await
        .unwrap();

    assert!(first.is_some());
    assert!(second.is_none());
}
