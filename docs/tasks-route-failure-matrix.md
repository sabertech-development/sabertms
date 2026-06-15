# Tasks route failure matrix

Tasks route failure matrix covers permitted-user route behavior, correlation id propagation, retryable failures, degraded states, and dashboard-ready metrics for the Saber TMS Tasks workspace.

## Route matrix

| Route | Operation | Expected permitted status | Stable failures | Retryable failures | Degraded state | Operator action |
| --- | --- | --- | --- | --- | --- | --- |
| `GET /api/tasks` | `task_list` | 200 | `invalid_task_limit`, `task_list_query_failed`, `rate_limited` | `task_list_query_failed`, `rate_limited` | `tasks_unavailable`, `task_filters_degraded` | Refresh tasks or narrow filters; preserve usable rows. |
| `POST /api/tasks` | `task_create` | 201 | `task_validation_failed`, `task_idempotency_required`, `task_create_failed`, `task_create_audit_failed` | `task_create_failed`, `task_create_audit_failed`, `rate_limited` | `task_create_unavailable` | Preserve the draft and retry only with the same idempotency key. |
| `GET /api/tasks/:id` | `task_detail` | 200 | `not_found`, `task_query_failed`, `rate_limited` | `task_query_failed`, `rate_limited` | `task_detail_unavailable`, `related_load_unavailable` | Keep the selected row and retry detail only. |
| `PATCH /api/tasks/:id` | `task_update` | 200 | `task_validation_failed`, `stale_task_update_conflict`, `task_concurrency_required`, `task_update_failed`, `task_update_audit_failed` | `stale_task_update_conflict`, `task_update_failed`, `task_update_audit_failed`, `rate_limited` | `task_update_unavailable` | Preserve edits, refresh the task, and reapply when safe. |
| `GET /api/tasks/:id/comments` | `task_comment_list` | 200 | `not_found`, `task_comments_query_failed`, `rate_limited` | `task_comments_query_failed`, `rate_limited` | `task_comments_unavailable` | Mark only comments degraded. |
| `POST /api/tasks/:id/comments` | `task_comment_create` | 201 | `task_comment_body_required`, `stale_task_update_conflict`, `task_comment_create_failed`, `task_comment_audit_failed` | `stale_task_update_conflict`, `task_comment_create_failed`, `task_comment_audit_failed`, `rate_limited` | `task_comments_unavailable` | Preserve comment drafts and retry comments only. |
| `GET /api/tasks/:id/activity` | `task_activity_list` | 200 | `not_found`, `task_activity_query_failed`, `rate_limited` | `task_activity_query_failed`, `rate_limited` | `task_activity_unavailable` | Mark only activity degraded. |
| `GET /api/dashboard/export?section=tasks` | `task_export` | 200 | `dashboard_export_not_permitted`, `dashboard_export_failed`, `dashboard_export_audit_failed` | `dashboard_export_failed`, `dashboard_export_audit_failed`, `rate_limited` | `task_export_unavailable` | Disable export only and keep task reads usable. |
| `POST /api/dashboard/bulk` | `task_bulk_action` | 200 | `dashboard_bulk_failed`, `task_bulk_review_query_failed`, `rate_limited` | `dashboard_bulk_failed`, `task_bulk_review_query_failed`, `rate_limited` | `task_bulk_actions_unavailable` | Keep skipped and blocked rows visible. |
| `POST /api/tasks/import` | `task_legacy_import_execute` | 201 | `task_import_validation_failed`, `task_import_execute_failed`, `task_import_audit_failed` | `task_import_execute_failed`, `task_import_audit_failed`, `rate_limited` | `task_import_unavailable` | Keep validation evidence and rerun only retryable failures. |
| `GET /api/tasks/notifications` | `task_notifications_list` | 200 | `task_notifications_query_failed`, `rate_limited` | `task_notifications_query_failed`, `rate_limited` | `task_notifications_unavailable` | Keep Tasks usable while notification delivery is unavailable. |

No normal permitted-user route should return 401, 403, or 500 for expected operational conditions. Authentication, permission, and infrastructure failures still use stable machine codes, but normal permitted-user workflows must surface actionable validation, stale update, degraded, retryable, or rate-limit responses instead of blanking the workspace.

Every failed route response must include or preserve a correlation id through the `x-correlation-id` response header or JSON body when the caller supplied one. Operators should see a terse action, while logs and audit evidence retain route, operation, company, actor, result, duration, and correlation id.

## Dashboard metrics

Dashboard-ready metrics are emitted or derived with `source=saber_tms`, `scope=tasks`, company, route, operation, metric name, numeric value, correlation id, and `dashboard_ready=true`.

Required metrics:

- `tasks_query_latency_ms`
- `tasks_mutation_failures_total`
- `tasks_overdue_count`
- `tasks_unassigned_count`
- `tasks_escalation_count`
- `tasks_bulk_action_failures_total`
- `tasks_error_rate`
- `tasks_queue_depth`
- `tasks_notification_failures_total`
- `tasks_import_failures_total`
- `tasks_stale_updates_total`
- `tasks_permission_denials_total`

## Degraded And Retryable States

Degraded states must be section-scoped whenever existing task rows are usable. Related record, comments, activity, export, bulk action, import, and notification failures should mark only the affected section unavailable.

Retryable errors include transient query failures, audit-write failures, rate limits, stale task updates after refresh, export generation failures, notification query failures, import execution failures, and bulk review failures. Non-retryable errors include validation failures, missing required fields, unsupported filters, missing permissions, and not found responses.

STLoads remains the loadboard of record. Tasks route failure handling may reference STLoads-origin follow-up task records, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
