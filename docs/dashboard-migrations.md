# Dashboard Migrations

## Order

1. `0018_dashboard_preferences.sql`
   - Creates the user-owned dashboard preference row used by existing dashboard routes.
2. `0019_dashboard_operational_tables.sql`
   - Adds dashboard saved layouts, dashboard audit events, and optional dashboard health snapshots.
   - Adds a company/user index to `dashboard_preferences`.

## Rollback

Rollback SQL for the operational dashboard tables lives at `docs/migration-rollbacks/0019_dashboard_operational_tables.sql`.

Rollback order is reverse migration order:

1. Stop any deployment writing `dashboard_saved_layouts`, `dashboard_audit_events`, or `dashboard_health_snapshots`.
2. Run `docs/migration-rollbacks/0019_dashboard_operational_tables.sql`.
3. Redeploy an application revision that does not depend on the removed tables.

## Tables

`dashboard_saved_layouts` stores named user layouts by company and user.

`dashboard_audit_events` stores sanitized dashboard route, operation, record, result, and correlation metadata.

`dashboard_health_snapshots` stores optional provider health state, latency, failure reason, and checked timestamp.
