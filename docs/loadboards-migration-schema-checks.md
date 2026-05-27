# Load Boards Migration Schema Checks

Load Boards uses existing Saber-owned tables for local workflow state. STLoads remains the load board of record; Saber records handoff intent, sync error review, webhook event history, reconciliation links, and audit evidence locally.

## Covered Migrations

- `backend/migrations/0002_loadboard_core.sql`
- `backend/migrations/0008_search_audit.sql`
- `backend/migrations/0013_tenant_isolation.sql`
- `backend/migrations/0014_standardized_search_audit.sql`
- `backend/migrations/0050_task_loadboard_links.sql`
- `backend/migrations/0053_loadboard_webhook_state_columns.sql`

## Schema Responsibilities

Handoff state is recorded in `load_events` using STLoads event types such as queued push, withdraw, close, and requeue facts.

Sync error state is read from STLoads-related `load_events` records and reviewed through retry, resolve, and dismiss actions.

Webhook event state is recorded in `load_events` and summarized on `loads` through STLoads state columns.

Reconciliation state links STLoads load board events to local tasks through `task_loadboard_links`.

Audit evidence is written to `search_audit_log` with route, operation, source, company, filters, result count, duration, and correlation id fields.

## Release Gate

Load Boards schema work is not complete unless migration checks confirm the required handoff, sync error, webhook event, reconciliation, and audit fields exist before route code depends on them.
