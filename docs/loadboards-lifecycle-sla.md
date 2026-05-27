# Load Boards Lifecycle SLA

Board lifecycle SLA rules define how the Load Boards tab monitors STLoads handoff records in queued, posted, failed, stale, booked, withdrawn, and closed states. STLoads remains the load board of record; Saber TMS owns local SLA interpretation, next-action labels, task follow-up, and audit evidence.

## Route Surface

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/events`
- `POST /api/dashboard/actions/create-task`

## Required Fields

- `lifecycle_sla_state`
- `lifecycle_sla_deadline_at`
- `lifecycle_sla_age_minutes`
- `lifecycle_sla_threshold_minutes`
- `lifecycle_sla_breach`
- `lifecycle_next_action`
- `queued_sla_minutes`
- `posted_sla_minutes`
- `failed_sla_minutes`
- `stale_sla_minutes`
- `booked_sla_minutes`
- `withdrawn_sla_minutes`
- `closed_sla_minutes`

## SLA Rules

| Board state | Threshold field | Expected operator behavior |
| --- | --- | --- |
| queued | `queued_sla_minutes` | Warn when a handoff waits too long to be accepted by STLoads; next action is review queue health or retry if eligible. |
| posted | `posted_sla_minutes` | Warn when a posted load has no carrier response or booking progress within policy. |
| failed | `failed_sla_minutes` | Warn immediately or at the configured threshold; next action is review error, retry, resolve, or create task. |
| stale | `stale_sla_minutes` | Warn when no fresh STLoads event or webhook has arrived inside the allowed window. |
| booked | `booked_sla_minutes` | Monitor booking evidence until local load workflow confirms the booked state. |
| withdrawn | `withdrawn_sla_minutes` | Monitor withdrawal confirmation and flag records that remain visible or unresolved too long. |
| closed | `closed_sla_minutes` | Monitor closure confirmation and archive readiness without reopening the public board state. |

## Display Rules

- SLA labels must be operator-safe and plain English.
- Missing timestamps render `SLA pending`, not fake ages or placeholder deadlines.
- `lifecycle_sla_breach` must never be inferred from browser-only demo data.
- The inspector must show the board state, SLA age, threshold, deadline, breach state, and lifecycle_next_action.
- Failed and stale rows must link to `GET /api/loadboard/stloads/errors` or `GET /api/loadboard/stloads/events` evidence when available.
- Task follow-up uses `POST /api/dashboard/actions/create-task` and does not mutate STLoads board records.

## Escalation Tasks

Lifecycle escalation tasks are local Saber follow-up tasks created when queued, posted, failed, or stale records exceed configured SLA thresholds. Escalation never mutates STLoads board records.

Required backend fields:

- `lifecycle_escalation_required`
- `lifecycle_escalation_task_route`
- `lifecycle_escalation_task_id`
- `lifecycle_escalation_reason`
- `lifecycle_escalation_owner`
- `lifecycle_escalation_due_at`

Escalation rules:

| Breached state | Escalation label | Task behavior |
| --- | --- | --- |
| queued | queued escalation | Create a task to review queue health, credential state, or retry eligibility. |
| posted | posted escalation | Create a task to review carrier response progress, message activity, or booking risk. |
| failed | failed escalation | Create a task to review error reason, retry route, resolution route, and customer impact. |
| stale | stale escalation | Create a task to review missing webhook/event freshness and confirm STLoads state. |

When a task is created through `POST /api/dashboard/actions/create-task`, the route records `lifecycle_escalation_created` with the board state, related load, SLA age, threshold, and owner. If a task already exists for the same load, state, and open SLA breach, the route records `lifecycle_escalation_duplicate_suppressed` and returns the existing task link. If the row is no longer breached or lacks enough evidence, the route records `lifecycle_escalation_skipped`.

Task copy must be operator-safe and plain English. No STLoads side effect is allowed from lifecycle escalation task creation.

## Boundary

STLoads remains the load board of record. Saber TMS lifecycle SLA rules explain local operational urgency and next action; they must not directly write STLoads database tables or bypass documented STLoads handoff routes.
