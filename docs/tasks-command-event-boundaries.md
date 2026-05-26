# Tasks Command And Event Boundaries

Tasks command and event boundaries keep operator requests separate from backend-recorded facts.

Tasks mutations treat incoming requests as Commands and persisted audit/activity timeline rows as Events.

Commands are operator intent. Events are recorded facts.

## Commands

Command routes:

- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

Command requirements:

- Authenticated company scope.
- Task permission policy for create, update, assign, comment, bulk, and admin paths.
- `x-sabertms-csrf: tasks.v1` on browser-origin task-owned mutations.
- Idempotency for retryable task mutations.
- Current-update conflict checks where the command changes an existing task.
- Rate-limit bucket assignment before task database side effects.
- Route-level audit/activity evidence with actor, company, route, operation, task id, related entity, correlation id, and redacted before/after values.

## Events

Event routes and stores:

- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/activity`
- `search_audit_log`
- Future durable task activity event storage

Event requirements:

- Events are recorded facts, not UI state.
- Event payloads include `command.kind=mutation_request`.
- Event payloads include `event.kind=recorded_fact`.
- Event payloads identify `event.source_of_truth=backend`.
- Event payloads preserve redacted `before` and `after` facts when route semantics include a changed task record.
- Comment events preserve redacted comment body evidence without storing raw sensitive contact, financial, credential, token, cookie, session, authorization, restricted note, or provider payload values.
- UI-only state is stripped before persistence.

## UI-Only State

These values control operator presentation only and must not become task fact data:

- selected row id from `/tasks?selected_id={task_id}`
- inspector open/closed state
- saved view
- density
- visible columns
- column widths
- sort presentation state not submitted as a backend filter
- active tab
- drawer state
- scroll position
- transient optimistic row state
- loading labels

The `/tasks` UI may use those values to shape the visual contract, but backend task records, audit rows, and activity rows must not treat them as source-of-truth facts.

## Source Of Truth

PostgreSQL task records, task comments, task audit rows, and future durable task activity events are the Saber TMS source of truth for task workflow.

Leptos route/query state controls operator view state only.

STLoads remains the loadboard of record. Task command/event separation may reference STLoads-origin follow-up tasks and STLoads issue metadata, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
