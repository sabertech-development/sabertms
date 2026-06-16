# Tasks customer and account sensitivity labels

Document: `docs/tasks-customer-account-sensitivity-labels.md`

Routes:

- `GET /api/tasks/:id/sensitivity-labels`
- `PUT /api/tasks/:id/sensitivity-labels`
- `GET /api/tasks?sensitivity_label={label}`

Tasks customer and account sensitivity labels store company-scoped labels in `task_sensitivity_labels` without writing private account details into task rows, list payloads, audit payloads, saved views, shift handoff notes, or supervisor review reasons.

Supported labels:

- `strategic_account`
- `vip`
- `restricted`
- `escalated`
- `payment_risk`
- `compliance_sensitive`
- `privacy_sensitive`

`GET /api/tasks/:id/sensitivity-labels` returns visible labels for an authenticated operator with Tasks read permission. Restricted labels are redacted unless the viewer has `tasks.sensitivity`, `tasks.compliance`, `tasks.review`, `tasks.supervisor_review`, `tasks.admin`, or `search.admin`. The response includes safe operational hints for effective priority, escalation, saved view filtering, shift handoff risk, supervisor review category, redaction state, and route metadata.

`PUT /api/tasks/:id/sensitivity-labels` replaces the label set for a single company-scoped task. Writes require `tasks.sensitivity`, `tasks.compliance`, `tasks.admin`, or `search.admin`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, company scope, and the Tasks write rate-limit bucket. The request accepts label tokens or their common human spellings and rejects unsupported labels with `invalid_task_sensitivity_label`. Restricted, payment-risk, compliance-sensitive, and privacy-sensitive labels are forced to restricted visibility.

Labels influence:

- Prioritization: restricted, payment-risk, compliance-sensitive, and privacy-sensitive labels map to customer-risk priority hints; VIP, strategic account, and escalated labels map to high-priority hints.
- Escalation: due escalation matching can use label tokens through customer tier and risk policy fields.
- Redaction: restricted labels are counted and redacted for unauthorized readers.
- Saved views: task list supports `sensitivity_label={label}` as a stable filter key.
- Shift handoff: high-risk and restricted labels appear in handoff risk selection without exposing private details.
- Supervisor review: label categories map to privacy, compliance, payment-risk, restricted-account, and VIP review categories.

Audit operation names are `task_sensitivity_labels_read` and `task_sensitivity_labels_updated`. Audit evidence records counts, visible label tokens, redaction state, effective priority, escalation hint, saved view key, shift handoff risk, supervisor review category, route, actor, task id, company scope, and correlation id. Audit payloads do not include private account data, restricted label reasons, credentials, tokens, payment details, private contacts, or raw provider payloads.

Stable errors include `invalid_task_sensitivity_label`, `invalid_task_sensitivity_visibility`, `too_many_task_sensitivity_labels`, `task_sensitivity_labels_query_failed`, `task_sensitivity_labels_update_failed`, `task_sensitivity_labels_audit_failed`, `task_csrf_required`, `task_idempotency_required`, `task_idempotency_conflict`, `forbidden`, `missing_company_scope`, `not_found`, and `database_unconfigured`.

STLoads remains the loadboard of record. Sensitivity labels govern local Saber TMS task workflow only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
