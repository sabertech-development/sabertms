# Tasks Runbook

This runbook covers production incidents for the Saber TMS Tasks workspace.

## Tasks runbook and recovery workflow

Use this workflow when task queues stop updating, task counts disagree, notifications fail, exports fail, background jobs stall, or source links break. The goal is to keep company-scoped task work visible, preserve audit evidence, avoid unsafe retries, and give operators customer-safe status language while engineering restores the affected dependency.

Escalation owner: Tasks on-call engineering owns route recovery, Operations owns operator triage and customer communication, Security owns auth or cross-company leakage risk, and Database on-call owns migration, lock, restore, or query-plan incidents.

## Route coverage

- `/tasks`
- `GET /api/auth/session`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/tasks/performance-targets`
- `GET /api/tasks/degradation-policy`
- `GET /api/tasks/notifications`
- `GET /api/tasks/notification-preferences`
- `GET /api/tasks/saved-views`
- `GET /api/tasks/calendar`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

## Auth failure

Impact: authenticated operators receive unexpected 401 or 403 responses on Tasks routes.

Recovery actions:

1. Check session cookie settings, `COOKIE_SECURE`, domain, and SameSite behavior.
2. Verify the operator has `tasks.*`, `search.read`, `search.admin`, or export permissions required by the route.
3. Confirm unsafe mutations include `x-sabertms-csrf` and required idempotency headers.
4. Review recent auth middleware, permission policy, and route mounting changes.
5. Escalate suspected credential exposure or permission drift to security.

## Queue backlog

Impact: overdue, unassigned, escalated, or blocked task counts rise and operators cannot clear the queue.

Recovery actions:

1. Check `tasks_overdue_count`, `tasks_unassigned_count`, and `tasks_escalation_count`.
2. Filter `/tasks` by queue, priority, SLA, escalation, and `source=stloads`.
3. Confirm assignment actions and queue ownership are available for authorized operators.
4. Prioritize critical unassigned, overdue, and STLoads sync issue tasks.
5. Record temporary manual assignment or escalation decisions in task comments or audit evidence.

## Task queues stop updating

Impact: `/tasks`, Dashboard task rows, Command Center task cards, or saved views stop reflecting new or changed work.

Diagnosis commands:

```powershell
cargo test -p broker-backend task_performance_targets_document_budgets_load_tests_and_release_blockers
npm run test:tasks:runbook
npm run test:tasks:negative
```

Route checks:

1. Verify `GET /api/auth/session` returns the expected company and role.
2. Compare `GET /api/tasks?limit=25`, `GET /api/dashboard/tasks`, and `/tasks` browser rows using the same company, filters, and selected queue.
3. Check `GET /api/tasks/performance-targets` for active list caps, timeout behavior, and index evidence.
4. Check `GET /api/tasks/degradation-policy` for dependency state before enabling workarounds.
5. Review structured logs for `task_queue_stale`, `tasks_route_latency_ms`, `tasks_query_plan_regression_total`, and `tasks_pagination_stability_check_total`.

Known safe retries:

- Browser refresh of `/tasks` with the same filters.
- Retry `GET /api/tasks` and `GET /api/dashboard/tasks`.
- Reapply saved view filters after `GET /api/tasks/saved-views` is healthy.
- Do not replay create/update/status/comment mutations unless idempotency evidence and operator intent are confirmed.

Recovery:

1. Keep loaded task rows visible and tell operators not to duplicate task creation.
2. Confirm database connectivity, task indexes, Code Engine revision, and recent migration status.
3. If only saved views are degraded, use default queue filters and preserve unsaved filter state.
4. If search is degraded, use direct queue/status/owner filters instead of global search.
5. Escalate to Database on-call when query plans no longer use company-scoped task indexes.

## Task counts disagree

Impact: sidebar badges, queue cards, Dashboard counts, Command Center counts, table totals, or export totals disagree for the same scope.

Diagnosis commands:

```powershell
cargo test -p broker-backend task_route_failure_matrix_documents_routes_errors_retries_and_safe_fallbacks
cargo test -p broker-backend task_feature_degradation_policy_keeps_unaffected_workflows_usable
```

Route checks:

1. Compare `GET /api/tasks`, `GET /api/dashboard/tasks`, `GET /api/tasks/service-level-widgets`, and any Command Center task count for the same company and filters.
2. Confirm `archive_scope`, owner, queue, priority, due, SLA, escalation, and saved-view filters are identical.
3. Review `task_count_mismatch`, `tasks_badge_stale_total`, `tasks_dashboard_count_mismatch_total`, and `tasks_command_center_count_mismatch_total`.

Known safe retries:

- Refresh count-only widgets and table rows.
- Clear stale browser cache while preserving route filters.
- Defer export signoff until counts reconcile or the mismatch has explicit owner acceptance.

Recovery:

1. Mark counts degraded in operator communications instead of silently choosing one count.
2. Use `GET /api/tasks` as the task-owned source for row-level triage.
3. File a release blocker if counts disagree after cache, filter, and role checks.

## Task mutation failure

Impact: create, update, assign, status, comment, escalation, or bulk task actions fail.

Recovery actions:

1. Check `tasks_mutation_failures_total` and route-level structured logs for route, operation, task id, result, duration, and correlation id.
2. Verify auth, permission, company scope, CSRF, idempotency, validation, and updated-at concurrency guards.
3. Check database connectivity and `search_audit_log` write failures before retrying unsafe actions.
4. Preserve visible rows and prompt operators to refresh when conflicts are detected.
5. Treat repeated mutation failures as a release blocker until regression tests pass.

## Notification failure

Impact: in-app, email, SMS, external delivery, due-task notifications, or notification preferences fail.

Diagnosis commands:

```powershell
cargo test -p broker-backend task_feature_degradation_policy_keeps_unaffected_workflows_usable
cargo test -p broker-backend task_webhook_event_publishing_documents_events_payloads_retries_and_routes
```

Route checks:

1. Check `GET /api/tasks/notifications`, `GET /api/tasks/notification-preferences`, and `POST /api/tasks/notifications/run-due` with an authorized operator.
2. Inspect `task_notifications_unavailable`, `tasks_notification_delivery_failed_total`, and `task_event_outbox_stalled`.
3. Confirm task mutations remain local, company-scoped, and audited even when notifications are degraded.

Known safe retries:

- Retry read-only notification routes.
- Retry due notification processing only once per idempotency window after confirming no duplicate delivery evidence.
- Keep task update, comment, and assignment routes available when only notification delivery is degraded.

Recovery:

1. Disable only notification-dependent controls.
2. Preserve task table, detail, comments, attachments, calendar, and updates.
3. Escalate external delivery failures to the integration owner with redacted payload evidence.

## Export failure

Impact: `GET /api/dashboard/export?section=tasks` fails, times out, returns capped exports repeatedly, or lacks audit evidence.

Recovery actions:

1. Check `tasks_export_failures_total`, export route logs, and sanitized audit rows.
2. Verify `search.export`, `tasks.export`, or admin permission for the operator.
3. Ask operators to narrow broad filters when row caps are repeatedly reached.
4. Confirm CSV headers remain allowlisted and restricted fields are excluded or redacted.
5. Treat missing export audit evidence as a release blocker.

## Background job stall

Impact: recurrence processing, due notifications, escalation runs, webhook event publishing, or outbox delivery stops progressing.

Diagnosis commands:

```powershell
cargo test -p broker-backend task_webhook_event_publishing_documents_events_payloads_retries_and_routes
cargo test -p broker-backend task_feature_degradation_policy_keeps_unaffected_workflows_usable
```

Route checks:

1. Check `POST /api/tasks/recurrences/run-due`, `POST /api/tasks/escalations/run-due`, `POST /api/tasks/notifications/run-due`, and `task_event_outbox` delivery evidence.
2. Review `task_event_outbox_stalled`, `tasks_due_recurrence_lag_seconds`, `tasks_escalation_run_failed_total`, and `tasks_notification_delivery_failed_total`.
3. Confirm failed background work does not block ordinary task reads, comments, or updates.

Known safe retries:

- Retry run-due routes with idempotency keys after checking previous run status.
- Replay pending outbox work only from the oldest eligible pending/retry rows.
- Do not force-publish raw provider payloads or unrestricted task comments.

Recovery:

1. Keep local task mutations available and audited.
2. Mark webhook publishing degraded when outbox delivery is stalled.
3. Escalate persistent worker stalls to Tasks on-call and Code Engine on-call.

## Source link break

Impact: linked Loads, Tracking, Documents, Accounting, EDI/Tenders, Load Boards, LTL, or source-record summaries fail from a task inspector or filtered queue.

Diagnosis commands:

```powershell
cargo test -p broker-backend task_feature_degradation_policy_keeps_unaffected_workflows_usable
npm run test:tasks:negative
```

Route checks:

1. Check `GET /api/tasks/:id`, `GET /api/tasks/:id/activity`, and the linked source route with the same company.
2. Check `GET /api/tasks/degradation-policy` for `related_load_unavailable` or linked-source fallback behavior.
3. Review `related_load_unavailable`, `tasks_source_link_failed_total`, and `tasks_cross_company_source_link_denied_total`.

Known safe retries:

- Retry the linked source read route.
- Open `/tasks?selected_id={task_id}&inspector=open` to preserve task context.
- Do not recreate source-linked tasks unless missing-source validation has passed and the original source owner approves.

Recovery:

1. Mark only the related source section unavailable.
2. Preserve task row, selected task, filters, comments, and local updates.
3. Escalate cross-company or missing-source evidence as a production blocker.

## Database issue

Impact: Tasks list, detail, comments, activity, export, preferences, or mutation routes fail because PostgreSQL is unavailable, slow, locked, or missing a migration.

Recovery actions:

1. Check database connectivity, active connections, locks, and slow query logs.
2. Review `tasks_query_latency_ms` and `docs/tasks-query-plans.md`.
3. Verify task migrations, task comments migration, dashboard preferences migration, and task index migration status.
4. Confirm company-scope predicates remain mandatory before rerunning migrations or deploying a rollback.
5. Escalate cross-company data risk as a production blocker.

## Rollback steps

1. Identify the last known good Code Engine revision, image digest, and git commit.
2. Confirm the current database schema is compatible with the rollback target before moving traffic.
3. For index-only task regressions, prefer forward fixes; if required, use `docs/migration-rollbacks/0035_task_query_indexes.sql` or `docs/migration-rollbacks/0051_task_saved_view_indexes.sql`.
4. For application regressions, roll back the Code Engine revision before running destructive database rollback.
5. Re-run smoke test commands against the rolled-back revision before marking the incident recovered.

Rollback links:

- `docs/tasks-disaster-recovery-validation.md`
- `docs/tasks-feature-degradation-policy.md`
- `docs/tasks-performance-targets.md`
- `docs/tasks-monitoring-alerts.md`
- `docs/migration-rollbacks/0035_task_query_indexes.sql`
- `docs/migration-rollbacks/0051_task_saved_view_indexes.sql`

## Monitoring labels

- `task_queue_stale`
- `task_count_mismatch`
- `task_notifications_unavailable`
- `task_export_unavailable`
- `task_event_outbox_stalled`
- `related_load_unavailable`
- `tasks_route_latency_ms`
- `tasks_query_plan_regression_total`
- `tasks_payload_cap_rejection_total`
- `tasks_permission_safe_error_total`

## Customer communication guidance

Use plain-English, customer-safe status language. Do not expose stack traces, SQL, database hostnames, provider payloads, credentials, bearer tokens, raw audit filters, internal-only notes, margin, cost, precise coordinates, or cross-company details.

Approved status language:

- "We are seeing delayed task updates for some operational queues. Existing visible tasks remain available while engineering investigates."
- "Some task counts may be temporarily stale. Operators are using the task-owned list as the source of record until counts reconcile."
- "Task notifications are delayed, but task records remain available and audited."
- "Task exports are temporarily unavailable. Operators can continue task work while we restore export service."
- "A linked source section is temporarily unavailable. The task record remains available and no source-system command has been sent."

Customer updates must include the impact, current safe workaround, next update time, owner, and whether customer action is required. Never say STLoads work was published, withdrawn, closed, requeued, booked, or mutated unless the loadboard-owned route evidence proves it.

## Smoke test commands

```powershell
cargo test -p broker-backend task_observability_contract_records_structured_logs_metrics_thresholds_and_runbook
cargo test -p broker-backend task_monitoring_alert_policy_has_owners_severity_thresholds_and_response_steps
cargo test -p broker-backend task_runbook_documents_incidents_rollback_smoke_and_routes
cargo test -p broker-backend task_mutation_audit_event_records_actor_route_state_and_redacts_sensitive_values
npm run test:tasks:runbook
npm run test:tasks:negative
```

Expected results: authenticated task smoke checks return scoped JSON or CSV without stack traces, demo records, broad cross-company data, leaked secrets, or missing route audit evidence. Unauthenticated smoke checks return 401 or the configured sign-in redirect without task payloads.

STLoads remains the loadboard of record. Task incident response may triage STLoads-origin follow-up tasks, but Tasks runbook actions must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
