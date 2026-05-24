# Dashboard Migrations

## Order

1. `0018_dashboard_preferences.sql`
   - Creates the user-owned dashboard preference row used by existing dashboard routes.
2. `0019_dashboard_operational_tables.sql`
   - Adds dashboard saved layouts, dashboard audit events, and optional dashboard health snapshots.
   - Adds a company/user index to `dashboard_preferences`.
3. `0021_task_source_record_refs.sql`
   - Adds `tasks.source_record_ref` for durable dashboard task links to non-UUID sources such as operational-health providers.
   - Backfills existing task source refs from `tasks.entity_id`.
4. `0022_load_assignment.sql`
   - Adds `loads.assigned_user_id` for dashboard load assignment.
   - Adds the company/assignee index used by dashboard owner displays and assignment refreshes.
5. `0023_dashboard_idempotency_keys.sql`
   - Adds `dashboard_idempotency_keys` for retry-safe dashboard mutations, bulk actions, exports, and loadboard pushes.
   - Stores the request hash and successful response needed to replay exact retries.

## Rollback

Rollback SQL lives in `docs/migration-rollbacks/`.

Rollback order is reverse migration order:

1. Stop any deployment writing dashboard task source refs or dashboard operational tables.
2. Run `docs/migration-rollbacks/0022_load_assignment.sql`.
3. Run `docs/migration-rollbacks/0021_task_source_record_refs.sql`.
4. Run `docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql` only after deploying an application revision that no longer requires dashboard idempotency keys.
5. Run `docs/migration-rollbacks/0019_dashboard_operational_tables.sql` if removing the operational tables too.
6. Redeploy an application revision that does not depend on the removed fields or tables.

## Tables

`dashboard_saved_layouts` stores named user layouts by company and user.

`dashboard_audit_events` stores sanitized dashboard route, operation, record, result, and correlation metadata.

`dashboard_health_snapshots` stores optional provider health state, latency, failure reason, and checked timestamp.

`tasks.source_record_ref` stores the durable dashboard source key for created tasks when the source is not guaranteed to fit `tasks.entity_id`.

`loads.assigned_user_id` stores the operator assigned to a load from the dashboard assignment workflow.

`dashboard_idempotency_keys` stores user-, company-, route-, key-, and request-hash scoped replay records for dashboard retries.
