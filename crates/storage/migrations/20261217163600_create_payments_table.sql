-- Add migration script here
CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    idempotency_key TEXT NOT NULL UNIQUE,
    order_id TEXT NOT NULL,
    amount NUMERIC(12, 2) NOT NULL CHECK (amount > 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
