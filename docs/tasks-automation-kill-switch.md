# Tasks automation kill switch

Document: `docs/tasks-automation-kill-switch.md`

Routes:

- `GET /api/tasks/automation-kill-switch`
- `PUT /api/tasks/automation-kill-switch`
- `POST /api/tasks/notifications/run-due`
- `POST /api/tasks/recurrences/run-due`
- `POST /api/tasks/escalations/run-due`

The Tasks automation kill switch stores company-scoped and system-scoped controls in `task_automation_kill_switches`. Effective behavior is the intersection of the system control and the company control, so either scope can pause noisy automation while preserving manual task continuity through `POST /api/tasks`.

Controls cover:

- Auto-created tasks
- Escalation automation
- Recurrence generation
- Webhook publishing through `task_event_outbox`
- Notification automation

`GET /api/tasks/automation-kill-switch` returns the current company controls, system controls, effective controls, paused automation names, pause scope, sanitized reason text, manual task continuity, route metadata, and audit operation. It requires an authenticated Saber session, company scope, Tasks read permission, and the Tasks read rate-limit bucket.

`PUT /api/tasks/automation-kill-switch` updates either the `company` scope or the `system` scope. Company-scope updates require `tasks.rules`, `tasks.admin`, or `search.admin`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, company scope, and the Tasks write rate-limit bucket. System-scope updates additionally require `tasks.admin` or `search.admin`. Reasons are normalized, capped, and redacted when they resemble credentials, tokens, passwords, secrets, or API keys.

Suppressed automation returns a successful zero-count run response with `suppressed: true` and a sanitized `suppression_reason`; it does not create due notifications, recurrence-generated tasks, escalation history, escalation notifications, or webhook outbox rows. Webhook publishing writes `task_event_publish_suppressed` audit evidence instead of writing `task_event_outbox`. Recurrence-generated tasks remain governed by recurrence generation and auto-created task controls. Manual task creation remains available.

Audit operation names include `task_automation_kill_switch_read`, `task_automation_kill_switch_updated`, `task_automation_suppressed`, and `task_event_publish_suppressed`. Audit evidence records enabled or paused controls, pause scope, redacted reason presence, suppression route, manual task continuity, and STLoads boundary without exposing restricted configuration values.

Stable errors include `invalid_task_automation_kill_switch_scope`, `task_automation_kill_switch_query_failed`, `task_automation_kill_switch_update_failed`, `task_automation_kill_switch_audit_failed`, `task_csrf_required`, `task_idempotency_required`, `task_idempotency_conflict`, `forbidden`, `missing_company_scope`, and `database_unconfigured`.

STLoads remains the loadboard of record. This kill switch controls local Saber TMS task automation only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
