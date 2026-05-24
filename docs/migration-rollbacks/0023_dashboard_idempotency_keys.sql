-- Rollback for backend/migrations/0023_dashboard_idempotency_keys.sql.
-- Run only after confirming no active dashboard revision requires idempotency replay records.

drop table if exists dashboard_idempotency_keys;
