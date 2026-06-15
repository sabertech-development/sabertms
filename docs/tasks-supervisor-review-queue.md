# Tasks supervisor review queue

Tasks supervisor review queue defines the v1 governance contract for tasks that require manager review, escalation approval, merge approval, blocked critical workflow review, or failed automation review. STLoads remains the loadboard of record; supervisor review may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

Supervisor review uses task-owned runtime routes. `GET /api/tasks/review-queue` returns the company-scoped review queue, and `GET /api/tasks/:id/review-decisions` plus `POST /api/tasks/:id/review-decisions` expose review decision history and mutation.

Covered routes:

- `GET /api/tasks`
- `GET /api/tasks?view=supervisor_review`
- `GET /api/tasks/review-queue`
- `GET /api/tasks/:id/review-decisions`
- `POST /api/tasks/:id/review-decisions`
- `GET /api/tasks?priority=critical&status=blocked`
- `GET /api/tasks?escalation=escalated`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/activity`
- `GET /api/tasks/:id/escalations`
- `POST /api/tasks/:id/escalations`
- `GET /api/tasks/:id/links`
- `POST /api/tasks/:id/links`
- `POST /api/tasks/:id/merge`
- `PATCH /api/tasks/:id`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export?section=tasks`

No new STLoads route and no STLoads mutation is introduced.

## Review categories

The supervisor review queue surfaces tasks requiring:

- manager review for high-risk operational decisions, customer-impacting exceptions, compliance-sensitive work, or repeated stale handoffs
- escalation approval for manual escalation, policy-generated escalation, duplicate escalation suppression review, or escalations that need queue or owner override
- merge approval before duplicate task evidence is merged into a retained task
- blocked critical workflow review for critical or high-priority tasks blocked by open dependencies, missing documents, accounting holds, tracking gaps, load closeout blockers, or STLoads sync issues
- failed automation review for rejected automated task creation, failed recommendations, failed recurrence generation, failed notification delivery, failed import validation, or automation that needs human approval before action

The queue must use backend task fields, activity evidence, escalation history, dependency state, related entity links, and audit rows. It must not invent browser-only review rows.

## Role restrictions

Restrict supervisor actions by role.

Required permissions:

| Review action | Required permission |
| --- | --- |
| read review queue | `tasks.read` plus supervisor, compliance, or admin role assignment |
| approve escalation | `tasks.escalate` or `tasks.admin` |
| reject escalation | `tasks.escalate` or `tasks.admin` |
| assign or reassign reviewed task | `tasks.assign` or `tasks.admin` |
| update reviewed task | `tasks.update` or `tasks.admin` |
| approve merge | `tasks.update` plus supervisor role, or `tasks.admin` |
| archive after review | `tasks.archive` or `tasks.admin` |
| export review queue evidence | `tasks.export` or `tasks.admin` |

Read-only users may view only permitted task rows and must not see review controls. Dispatchers may see tasks assigned to them, but supervisor approval actions must remain disabled unless their role includes the required permission and review authority. Review mutations require the Tasks CSRF header, idempotency key, company scope, stale-update guard, and route-owned audit.

## Outcomes and audit

Track review outcome, reviewer, timestamp, and reason for every supervisor action.

Stable review outcomes:

- `approved`
- `rejected`
- `changes_requested`
- `reassigned`
- `resolved`

Required audit operation names:

- `task_review_approved`
- `task_review_rejected`
- `task_review_changes_requested`
- `task_review_reassigned`
- `task_review_resolved`

Each audit event records task id, company, reviewer, reviewer role, timestamp, route, operation, review category, review outcome, reason, before state, after state, related entity reference, correlation id, and redacted values. Reasons are required for rejected, deferred, escalated, merged, archived, or reassigned outcomes.

## Activity linkage

Link review results back to task activity history. `GET /api/tasks/:id/activity` must expose the review outcome as task activity evidence after durable activity storage is available. Until then, review outcomes must be auditable through `search_audit_log` with enough route and operation context to reconstruct activity.

The inspector should show review state from backend-owned fields or activity evidence only. It must preserve the dense enterprise Tasks visual contract: compact controls, terse labels, no demo review cards, no placeholder rows, and no browser-invented review decisions.

## Production readiness

Production readiness is blocked when:

- review categories are not documented
- supervisor actions are not role restricted
- review outcome, reviewer, timestamp, and reason are not auditable
- review results cannot be linked back to task activity history
- merge approval bypasses evidence preservation
- escalation approval bypasses escalation permissions
- failed automation review can complete, delete, export, or escalate tasks without explicit policy
- route documentation in `apiroutes.md` is missing
- STLoads side-effect boundaries are unclear

The supervisor review queue is complete only when every review decision is company-scoped, permission-gated, auditable, activity-linked, and safe for production task workflow operations.
