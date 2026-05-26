# Tasks shift handoff workflow

Allow unresolved tasks to be handed off between users, teams, or queues without changing STLoads board state.

## Routes

- Browser inspector route: `/tasks?selected_id={task_id}&inspector=open`
- Create handoff route: `POST /api/tasks/:id/handoffs`
- Handoff history route: `GET /api/tasks/:id/handoffs`
- Task update compatibility route: `PATCH /api/tasks/:id`
- Dashboard assignment compatibility route: `POST /api/dashboard/actions/assign`
- Activity and audit route: `GET /api/tasks/:id/activity`

## Contract

`POST /api/tasks/:id/handoffs` requires authentication, `tasks.assign`, `tasks.admin`, or compatible legacy assignment authority, company scope, the Tasks CSRF token, idempotency, and the Tasks write rate-limit bucket. The route rejects completed or cancelled tasks because only unresolved tasks can be handed off.

Request bodies identify a receiving user, team, or queue plus a handoff reason. Require handoff notes for high-priority, overdue, escalated, or blocking tasks, including blocked tasks and tasks blocked by unresolved dependencies.

Track sender, receiver, timestamp, and handoff reason in the `task_shift_handoff` audit event. The audit event also records before and after task assignment state, route, correlation id when supplied, and redacted notes. Show handoff history in the task inspector and audit log by reading `GET /api/tasks/:id/handoffs` and linking related audit activity through `GET /api/tasks/:id/activity`.

STLoads remains the loadboard of record. Shift handoff routes mutate only local Saber TMS task owner and queue state; they must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
