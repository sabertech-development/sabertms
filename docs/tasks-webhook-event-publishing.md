# Tasks webhook and event publishing

Tasks webhook and event publishing defines the outbound event contract for Saber TMS task workflow changes. It is not an inbound webhook receiver and it is not a STLoads integration authority. STLoads remains the loadboard of record; task events may reference STLoads-origin issues but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

No new inbound webhook route is added for this task. Task events are emitted by existing authenticated task mutation routes and consumed asynchronously by the publishing worker or integration delivery layer.

Task events are persisted in `task_event_outbox` from migration `0376_task_event_outbox.sql`. The outbox is tenant-scoped by `company_name`, deduped by `company_name`, `event_type`, `task_id`, and `idempotency_key`, and stores `event_id`, `event_type`, `schema_version`, `task_id`, redacted `payload`, producer `route`, producer `operation`, `correlation_id`, delivery status, attempt count, next attempt time, last error class, and dead-letter reason.

Routes that can produce task workflow events:

- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `POST /api/tasks/:id/escalations`
- `POST /api/tasks/:id/handoffs`
- `POST /api/tasks/bulk/review`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`
- `GET /api/tasks/:id/activity`

`GET /api/tasks/:id/activity` is read-only route coverage for operator-visible event evidence. It does not publish, retry, or mutate events.

No new STLoads route and no STLoads mutation is introduced.

## Event types

Publish these events for task workflow changes where supported:

| Event type | Triggering workflow | Notes |
| --- | --- | --- |
| `task.created` | Task creation through `POST /api/tasks` or compatible dashboard task creation. | Includes related entity reference and source kind when present. |
| `task.assigned` | Owner, queue, or assignee changes. | Covers assign and reassign workflows. |
| `task.updated` | Title, priority, due date, queue, type, related entity, SLA, blocker, or other mutable task fields change. | Excludes comment body from broad payloads. |
| `task.commented` | Comment creation through `POST /api/tasks/:id/comments`. | Includes comment id and redacted excerpt metadata only. |
| `task.escalated` | Escalation creation through `POST /api/tasks/:id/escalations`. | Includes escalation level, target, and redacted reason metadata. |
| `task.completed` | Task status moves to completed. | Status event only; does not close a load or STLoads posting. |
| `task.canceled` | Task status moves to cancelled or canceled. | Payload normalizes the event name to `task.canceled`. |
| `task.reopened` | Completed or cancelled task moves back to an active state. | Includes previous status and new status. |
| `task.archived` | Task archive workflow marks a task archived. | Hard delete is not implied. |
| `task.merged` | Merge or link workflow makes one task the survivor and links evidence. | Include survivor task id and merged task ids. |
| `task.deleted` | Administrative delete workflow, where supported. | Only publish when an approved delete route exists; normal cancel/archive workflows are preferred. |

## Payload contract

Every tenant-safe event payload must use stable event IDs and the `tasks.v1` schema_version.

Required fields:

- `event_id`: stable UUID or deterministic idempotency-derived identifier for this published event.
- `event_type`: one of the documented task event types.
- `schema_version`: `tasks.v1`.
- `company_name`: authenticated tenant scope.
- `task_id`: task record id.
- `occurred_at`: server timestamp in RFC3339 format.
- `actor_user_id`: authenticated actor when available.
- `actor_email`: authenticated actor email when available.
- `route`: route that produced the workflow event.
- `operation`: backend operation or audit operation name.
- `correlation_id`: request correlation id when supplied.
- `idempotency_key`: command idempotency key or deterministic event idempotency key.
- `related_entity_type`: related record type when present.
- `related_entity_id`: related record id when present.
- `before`: redacted before state for changed fields when available.
- `after`: redacted after state for changed fields when available.

Payloads must be tenant-safe event payloads. They must not include credentials, tokens, cookies, session ids, authorization headers, API keys, webhook secrets, raw provider payloads, SQL errors, stack traces, restricted notes, unredacted comment bodies, financial details, or cross-company data. STLoads references are identifiers and workflow context only; they are not STLoads commands.

## Delivery and retry

Outbound delivery must support retry, dead-letter handling, and idempotent consumers.

Delivery requirements:

- Event creation is idempotent by `event_id` and `idempotency_key`.
- Consumers must treat `event_id` as the idempotency key for dedupe.
- Producer duplicate suppression uses `task_event_outbox_company_idempotency_unique`.
- Publishing retries use bounded exponential backoff.
- Retry state records attempt count, next attempt time, last error class, last attempted route or endpoint, and delivery status.
- Dead-letter rows retain the redacted event payload, final error class, attempt count, first failure time, last failure time, and remediation owner.
- Replay from dead-letter must preserve the original `event_id`.
- A failed outbound webhook delivery must not roll back the task mutation after the task transaction commits.
- If event outbox persistence fails after the task mutation commits, write sanitized audit operation `task_event_publish_failed` and surface the failure through monitoring instead of exposing raw webhook errors to operators.
- A failed delivery must surface to monitoring and task activity evidence without exposing secrets.

## Production readiness

Production readiness requires:

- event contract tests for every documented event type
- permission and company-scope coverage for every route that emits an event
- retry and dead-letter evidence in staging
- idempotent consumer documentation for integration partners
- redaction tests for comment, escalation, related entity, financial, credential, and STLoads reference fields
- monitoring for publish failures, retry backlog, dead-letter backlog, and duplicate suppression
- route documentation in `apiroutes.md`

Task event publishing is complete only when operators can trust task mutations to produce durable integration evidence without weakening the enterprise Tasks visual contract or treating STLoads as anything other than the loadboard of record.
