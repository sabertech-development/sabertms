# Customer Automation Rules

Customer automation rules provide tenant-scoped controls for customer-specific automation in the Customers inspector. The data is stored in `customer_automation_rules` by `backend/migrations/0178_customer_automation_rules.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/automation-rules`, `POST /api/customers/:id/automation-rules/dry-run`, and `PUT /api/customers/:id/automation-rules`.

Rules support auto-created tasks, customer updates, load blocking, tender handling, document requirements, and escalation. Each rule tracks rule key, rule type, enabled state, dry-run requirement, dry-run pass state, condition summary, action summary, priority, optional escalation minutes, optional task type, document types, notification channels, last dry-run timestamp, and notes. Rule keys are required and unique within a customer. Conditions and actions are required.

Automation changes require customer admin permission, company scope, CSRF `customers.v1`, idempotency, stable automation validation errors, and `customer_automation_rules_update` audit evidence with before and after values. Enabled rules that require dry-run validation are rejected until `dry_run_passed` is true.

Dry-run validation uses `POST /api/customers/:id/automation-rules/dry-run` to validate planned enabled rules before mutation. The dry-run response includes `valid`, `would_enable_count`, `dry_run_required_count`, `planned_actions`, and `blockers` without writing automation rows or mutation audit records.

This feature adds no IBM deployment route, external publication route, or STLoads mutation path. Run `scripts/customers-automation-rules-check.ps1` after changing automation storage, validation, inspector rendering, route documentation, or rollback classification.
