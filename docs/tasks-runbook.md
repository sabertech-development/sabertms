# Tasks Runbook

This runbook covers production incidents for the Saber TMS Tasks workspace.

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

## Task mutation failure

Impact: create, update, assign, status, comment, escalation, or bulk task actions fail.

Recovery actions:

1. Check `tasks_mutation_failures_total` and route-level structured logs for route, operation, task id, result, duration, and correlation id.
2. Verify auth, permission, company scope, CSRF, idempotency, validation, and updated-at concurrency guards.
3. Check database connectivity and `search_audit_log` write failures before retrying unsafe actions.
4. Preserve visible rows and prompt operators to refresh when conflicts are detected.
5. Treat repeated mutation failures as a release blocker until regression tests pass.

## Export failure

Impact: `GET /api/dashboard/export?section=tasks` fails, times out, returns capped exports repeatedly, or lacks audit evidence.

Recovery actions:

1. Check `tasks_export_failures_total`, export route logs, and sanitized audit rows.
2. Verify `search.export`, `tasks.export`, or admin permission for the operator.
3. Ask operators to narrow broad filters when row caps are repeatedly reached.
4. Confirm CSV headers remain allowlisted and restricted fields are excluded or redacted.
5. Treat missing export audit evidence as a release blocker.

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

## Smoke test commands

```powershell
cargo test -p broker-backend task_observability_contract_records_structured_logs_metrics_thresholds_and_runbook
cargo test -p broker-backend task_monitoring_alert_policy_has_owners_severity_thresholds_and_response_steps
cargo test -p broker-backend task_runbook_documents_incidents_rollback_smoke_and_routes
cargo test -p broker-backend task_mutation_audit_event_records_actor_route_state_and_redacts_sensitive_values
```

Expected results: authenticated task smoke checks return scoped JSON or CSV without stack traces, demo records, broad cross-company data, leaked secrets, or missing route audit evidence. Unauthenticated smoke checks return 401 or the configured sign-in redirect without task payloads.

STLoads remains the loadboard of record. Task incident response may triage STLoads-origin follow-up tasks, but Tasks runbook actions must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
