# Customer Operational Playbook

Customer operational playbook support stores one tenant-scoped playbook per customer in `customer_operational_playbooks` from `backend/migrations/0246_customer_operational_playbooks.sql`. Customer detail returns `operational_playbook`, and focused routes expose `GET /api/customers/:id/operational-playbook` and `PUT /api/customers/:id/operational-playbook`.

The playbook stores `dispatch instructions`, `escalation rules`, `after-hours process`, `facility quirks`, `document process`, `billing process`, `exception handling`, and `sensitive instructions`. The customer inspector shows the Playbook section so operations can review dispatch, escalation, after-hours, facility, document, billing, and exception handling instructions without leaving the customer record.

Sensitive instructions are permission-gated by `customers.operational_playbook.sensitive`, `customers.admin`, or `search.admin`. Reads without that permission return `sensitive_instructions_restricted` and omit the sensitive text; writes containing sensitive instructions return `customer_operational_playbook_sensitive_forbidden` unless the actor has the sensitive permission. This permission-gate keeps sensitive instructions separate from the normal operational process fields.

Writes require customer update permission, CSRF `customers.v1`, idempotency, at least one populated playbook field, and a bounded text payload. Stable errors include `missing_customer_operational_playbook_fields`, `too_many_customer_operational_playbook_chars`, `customer_operational_playbook_query_failed`, `customer_operational_playbook_update_failed`, `customer_operational_playbook_audit_failed`, and `customer_operational_playbook_sensitive_forbidden`.

Successful changes write `customer_operational_playbook_update` audit evidence through `write_customer_operational_playbook_audit` and `customer_operational_playbook_audit_event`, including before and after playbook snapshots, process fields, sensitive-instruction presence only, and permission-gate evidence.
