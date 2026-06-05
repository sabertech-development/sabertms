# Customer Purge Workflow

Customer purge workflow uses `POST /api/customers/:id/purge/preview` and `POST /api/customers/:id/purge`. Storage is tenant scoped in `customer_purge_workflows` from `backend/migrations/0227_customer_purge_workflows.sql`.

The preview route requires admin permission and records affected records before purge across profile, contacts, locations, documents, notes, audit, API events, and portal users. It also reports retention eligibility, legal hold state, active operational references, and blockers.

The execute route requires admin permission, CSRF `customers.v1`, `idempotency-key`, a reason, and `confirm=true`. It blocks purge when retention eligibility is false, legal hold is active, or active operational references exist. Blocked decisions are recorded as `customer_purge_blocked`.

purge decisions are audited with `customer_purge_previewed`, `customer_purge_blocked`, and `customer_purge_executed`. The workflow records active operational references and affected records before purge before any state change. Successful execution marks the customer archived and load-creation-blocked while preserving auditable purge evidence.

Stable errors include `customer_purge_admin_required`, `customer_purge_reason_required`, `customer_purge_confirmation_required`, `customer_purge_retention_not_eligible`, `customer_purge_legal_hold_active`, `customer_purge_active_references`, `customer_purge_preview_failed`, `customer_purge_execute_failed`, and `customer_purge_audit_failed`.
