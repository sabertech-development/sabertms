# Tasks shift handoff view

Task 158 adds a shift-wide handoff surface for operators and supervisors. `GET /api/tasks/shift-handoff` generates the current company-scoped handoff view with open tasks, blocked tasks, overdue work, owner notes, next safe action, high-risk customers, and unresolved escalations. The view supports `owner=me|unassigned|{email}`, `queue={queue}`, `risk=all|blocked|overdue|escalated|high_risk_customer`, and `limit=1..100`.

`POST /api/tasks/shift-handoff` allows operators with task update permission to add a handoff note for an unresolved task. The route requires an authenticated Saber session, company scope, Tasks CSRF, idempotency, and the Tasks write rate-limit bucket. Payload fields are `task_id`, `note`, optional `visibility=team|supervisor|restricted`, and optional `next_safe_action`.

Visibility rules prevent restricted internal, financial, or cross-company data from being exposed. Notes containing credentials, margin, cost, invoice, banking, internal-only, cross-company, sensitive contact, or similar content are rejected. Restricted or supervisor notes return `[restricted]` unless the viewer has admin, audit, or `tasks.shift_handoff_restricted` permission. High-risk customer rows hide customer names from non-restricted viewers while preserving the risk signal and next safe action.

Successful reads write `task_shift_handoff_view_read`. Successful note creation writes `task_shift_handoff_note_added`; audit payloads record note id, task id, visibility, and next-safe-action presence without storing the note body in audit evidence. Stable failures include authentication, company scope, permission, CSRF, idempotency, rate limit, invalid filter, invalid note, resolved task, missing task, database query, note write, audit, and idempotency-store errors.

Route coverage: `GET /api/tasks/shift-handoff`, `POST /api/tasks/shift-handoff`, existing task detail routes, existing per-task handoff history routes, and existing audit/activity surfaces. STLoads remains the loadboard of record; this task adds no STLoads mutation route, IBM deployment route, build step, commit, deploy, or git push.
