use sqlx::{PgPool, types::Uuid};

pub async fn record_payment(
    pool: &PgPool,
    idempotency_key: &str,
    order_id: &str,
    amount: f64,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
            INSERT INTO payments (
                idempotency_key,
                order_id,
                amount
            )
            VALUES ($1, $2, $3::numeric)
            ON CONFLICT (idempotency_key)
            DO UPDATE SET
                idempotency_key = EXCLUDED.idempotency_key
            WHERE
                payments.order_id = EXCLUDED.order_id
                AND payments.amount = EXCLUDED.amount
            RETURNING id
        "#,
    )
    .bind(idempotency_key)
    .bind(order_id)
    .bind(amount)
    .fetch_optional(pool)
    .await
}
