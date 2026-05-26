# Tasks accounting workflow integration

Saber TMS accounting tasks are local workflow records for billing and settlement follow-up. STLoads remains the loadboard of record; these routes do not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Routes:

- `GET /api/tasks/accounting/:record_kind/:record_id/tasks`
- `POST /api/tasks/accounting/:record_kind/:record_id/tasks`
- `POST /api/tasks/accounting/:record_kind/:record_id/complete`

Operator outcomes:

- Create tasks for billing holds, missing rate confirmations, invoice disputes, customer approval delays, and carrier pay review.
- Link accounting tasks to invoice or settlement records through durable `task_accounting_links` rows.
- Restrict accounting task fields by permission.
- Audit accounting task completion.

All accounting workflow routes require task permission, `search.accounting` or admin visibility, company scope, and the Tasks rate-limit bucket. Mutations also require `x-sabertms-csrf: tasks.v1` and an idempotency key.

`POST /api/tasks/accounting/:record_kind/:record_id/tasks` accepts `issue_kind`, optional `title`, optional `priority`, optional `queue`, optional `assigned_user_id`, optional `due_at`, and optional `restricted_fields`. Valid issue kinds are `billing_hold`, `missing_rate_confirmation`, `invoice_dispute`, `customer_approval_delay`, and `carrier_pay_review`. Created tasks use task type `billing_review`, source `accounting_workflow`, and default queue `billing`.

`record_kind=invoice` validates the invoice row inside the authenticated company. `record_kind=settlement` stores the settlement reference as an operator-supplied accounting reference. Missing or cross-company invoice records fail closed with `task_accounting_cross_company_forbidden`.

`POST /api/tasks/accounting/:record_kind/:record_id/complete` marks the linked task complete, records completion metadata on the accounting link, and writes `task_accounting_task_completed`. Restricted accounting fields are stored only on the accounting link and are redacted from generic task audit snapshots.

Audit events:

- `task_accounting_task_created`
- `task_accounting_link_created`
- `task_accounting_task_completed`

Migration: `backend/migrations/0048_task_accounting_links.sql`.
