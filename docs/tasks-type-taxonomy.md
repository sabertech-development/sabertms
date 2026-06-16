# Tasks type taxonomy

Behavior documentation: `docs/tasks-type-taxonomy.md`

Tasks type taxonomy standardizes operator task types for tracking, document, billing, carrier, customer, tender, load, LTL, exception, compliance, and follow-up work. It replaces uncontrolled task type entry with normalized tokens, source-module rules, required fields, default priority, default SLA, default queue or owner rule, available actions, and permission gating.

## Routes

| Route | Purpose | Controls |
| --- | --- | --- |
| `GET /api/tasks/type-taxonomy` | Return the task types visible to the authenticated operator, including allowed source modules, required fields, defaults, available actions, and required permission. | Authenticated session, company scope, `tasks.read` or `search.read`, Tasks read rate limit. |
| `POST /api/tasks` | Creates only standardized task types. Missing priority and queue inherit taxonomy defaults when assignment rules do not supply an owner or queue. | Authenticated session, company scope, `tasks.create`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, Tasks write rate limit. |
| `PATCH /api/tasks/:id` | Rejects task type changes that do not fit the existing task source module or required related record rules. | Authenticated session, company scope, `tasks.update`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, `expected_updated_at`, Tasks write rate limit. |
| `POST /api/tasks/templates` | Template task types inherit taxonomy defaults for priority, queue, SLA, and source compatibility. | Template management permission, company scope, Tasks CSRF, Tasks write rate limit. |
| `POST /api/tasks/import/validate` | Import rows must use standardized task type aliases and same-company related source records. | Task create/admin permission, company scope, Tasks CSRF, validation-only behavior. |

## Standard types

| Task type | Source modules | Required fields | Default priority | Default SLA minutes | Default queue | Permission | Actions |
| --- | --- | --- | --- | ---: | --- | --- | --- |
| `tracking_check` | tracking, load | title, related_entity | high | 60 | tracking | `search.loads` | assign, comment, complete, escalate, link_load |
| `document_request` | document, load, carrier, customer, shipper | title, related_entity, evidence | normal | 240 | documents | `search.documents` | assign, comment, request_document, complete |
| `billing_review` | invoice, load, customer, carrier | title, related_entity | high | 180 | billing | `search.accounting` | assign, comment, complete, escalate, link_invoice |
| `carrier_call` | carrier, load, tracking | title, related_entity | normal | 120 | carrier | `search.network` | assign, comment, complete, link_carrier |
| `customer_update` | customer, load, tracking | title, related_entity | normal | 90 | customer_service | `search.network` | assign, comment, complete, link_customer |
| `tender_follow_up` | edi_tender, load, loadboard | title, related_entity | high | 45 | tenders | `search.loads` | assign, comment, complete, escalate, link_tender |
| `load_follow_up` | load, tracking, loadboard, task | title, related_entity | normal | 240 | dispatch | `search.loads` | assign, comment, complete, escalate, link_load |
| `ltl_follow_up` | ltl_order, load, customer | title, related_entity | normal | 240 | ltl | `search.loads` | assign, comment, complete, link_ltl_order |
| `exception_resolution` | load, tracking, task | title, related_entity, reason | critical | 60 | exceptions | `search.loads` | assign, comment, complete, escalate, link_load |
| `compliance_review` | carrier, customer, shipper, location, asset, task | title, related_entity, reason | high | 480 | compliance | `tasks.compliance` | assign, comment, complete, escalate, legal_hold |
| `general_follow_up` | task, load, customer, carrier, shipper, location | title | normal | 480 | general | `tasks.read` | assign, comment, complete |

Stable validation errors are `invalid_task_type`, `invalid_task_type_source`, `task_type_required_related_entity`, and `task_type_forbidden`. STLoads remains the loadboard of record; `stloads_sync_issue`, tender, tracking, load, and LTL task types are Saber TMS follow-up records and do not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## API log

Tasks type taxonomy:
- `GET /api/tasks/type-taxonomy`
- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/templates`
- `POST /api/tasks/import/validate`
