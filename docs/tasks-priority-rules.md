# Tasks priority rules

Behavior documentation: `docs/tasks-priority-rules.md`

Tasks priority rules define Normal, High, Critical, Revenue Risk, Customer Risk, and SLA Risk behavior for sorting, escalation, notification, and bulk action safety. STLoads remains the loadboard of record; priority changes mutate local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Routes

| Route | Purpose | Controls |
| --- | --- | --- |
| `GET /api/tasks/priority-rules` | Return active priority rules, ranks, sort buckets, escalation behavior, notification behavior, bulk action rule, and downgrade requirements. | Authenticated session, company scope, `tasks.read` or `search.read`, Tasks read rate limit. |
| `PATCH /api/tasks/:id` | Updates task priority through the existing task update route. Downgrades from Critical, Revenue Risk, Customer Risk, or SLA Risk require a reason and `tasks.priority_downgrade`, `tasks.admin`, or `search.admin`. | Authenticated session, company scope, `tasks.update`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, `expected_updated_at`, Tasks write rate limit. |
| `PATCH /api/tasks/bulk/priority` | Planned task-owned bulk priority route. Until implemented, Dashboard bulk compatibility must follow these same downgrade, confirmation, permission, and audit rules. | Planned route; bulk downgrade must require confirmation, reason, and priority downgrade permission. |

## Priority classes

| Priority | Rank | Sort bucket | Escalation | Notification | Bulk rule |
| --- | ---: | --- | --- | --- | --- |
| `normal` | 20 | standard_work | No automatic escalation; due-date escalation policies may still apply. | Assignment and due-soon notifications only. | Bulk changes allowed with normal confirmation. |
| `high` | 50 | expedited_work | Eligible for high-priority escalation windows. | Notify owner and queue when assigned, due soon, or overdue. | Bulk downgrade requires review confirmation. |
| `critical` | 100 | critical_work | Immediate supervisor escalation and escalation-policy matching. | Notify owner, queue, and supervisor channels. | Bulk downgrade blocked without priority downgrade permission and reason. |
| `revenue_risk` | 85 | financial_risk_work | Route to billing or accounting escalation when stale or overdue. | Notify owner and billing queue. | Bulk downgrade blocked without priority downgrade permission and reason. |
| `customer_risk` | 90 | customer_risk_work | Route to customer-risk supervisor review when stale or overdue. | Notify owner, customer service queue, and supervisor channels. | Bulk downgrade blocked without priority downgrade permission and reason. |
| `sla_risk` | 80 | sla_risk_work | Route to SLA escalation when due window is missed or stale. | Notify owner and queue when due soon, stale, or overdue. | Bulk downgrade blocked without priority downgrade permission and reason. |

Stable downgrade errors are `task_priority_downgrade_approval_required`, `task_priority_downgrade_permission_required`, and `task_priority_customer_risk_downgrade_denied`. Priority audit operations are `task_priority_change` and `task_priority_downgrade_denied`. Priority side-effect metadata uses `task_priority_escalation_required`, `task_priority_notification_required`, and `task_priority_bulk_confirmation_required` so release checks can verify escalation, notification, and bulk safety behavior.

## API log

Tasks priority rules:
- `GET /api/tasks/priority-rules`
- `PATCH /api/tasks/:id`
- `PATCH /api/tasks/bulk/priority`
