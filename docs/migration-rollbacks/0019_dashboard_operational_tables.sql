-- Rollback for backend/migrations/0019_dashboard_operational_tables.sql.
-- Run only after confirming no active deployment still writes these dashboard tables.

drop table if exists dashboard_health_snapshots;
drop table if exists dashboard_audit_events;
drop table if exists dashboard_saved_layouts;

drop index if exists dashboard_preferences_company_user_idx;
