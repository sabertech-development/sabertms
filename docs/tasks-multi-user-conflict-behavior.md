# Tasks Multi-Tab And Multi-User Behavior

Tasks multi-tab and multi-user behavior is route-owned by the existing updated-at concurrency contract and adds no standalone endpoint.

Task mutations use current-update conflict protection so stale browser state cannot overwrite newer task state.

## Route Coverage

- `GET /api/dashboard/tasks`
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

## Same User Editing A Task In Two Tabs

When the same user editing a task in two tabs opens the same task twice, each tab keeps the task row `updated_at` value it last received from `GET /api/dashboard/tasks`, `GET /api/tasks`, or `GET /api/tasks/:id`.

State-changing task routes send that value as `expected_updated_at` for `PATCH /api/tasks/:id` and `expected_task_updated_at` for `POST /api/tasks/:id/comments`. The first tab to mutate the task may succeed and receives the backend-authoritative updated task state. The second tab still holds the old timestamp and must receive `409 task_concurrency_conflict` when it submits a stale mutation.

The stale tab must restore the last backend-authoritative row, preserve selected task, preserve filters, preserve pagination, preserve inspector context, and show `Updated by another user. Refresh.`. Refreshing the tab reloads the current task row before the operator retries.

## Two Users Editing The Same Task

When two users editing the same task submit competing updates, the backend treats the conflict the same way as two tabs. The current row timestamp belongs to the task, not the browser session. A stale request from any user returns `409 task_concurrency_conflict`.

The response must not leak the other user's private data. The UI message remains terse and route-owned: `Updated by another user. Refresh.`. The operator must refresh before retrying the mutation.

## Comment Conflict Handling

`POST /api/tasks/:id/comments` requires `expected_task_updated_at` so a stale inspector comment cannot attach to an outdated task state without an operator refresh. Stale comments return `409 task_concurrency_conflict`; missing guards return `task_concurrency_required`.

The UI keeps the draft comment local, restores backend-authoritative task and comment rows where available, preserves selected task, filters, pagination, and inspector context, and prompts refresh before retry.

## Dashboard Compatibility Routes

Dashboard compatibility task actions continue using their current selected-row backend validation until task-owned assignment, status, priority, due-date, and bulk mutation routes replace them. Planned task-owned routes must carry the same updated-at guard and stale conflict behavior before production use.

## Production Gate

Tasks release is blocked when:

- task-owned mutation routes omit `expected_updated_at`, `expected_task_updated_at`, or equivalent current-update protection
- stale mutations do not return `409 task_concurrency_conflict`
- same-user two-tab behavior can overwrite newer task state
- two-user behavior can overwrite newer task state
- conflict UI loses selected task, filters, pagination, or inspector context
- conflict UI omits `Updated by another user. Refresh.`
- stale comment submission drops the draft without operator action

STLoads remains the loadboard of record. Task conflict handling protects Saber TMS task workflow state and must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
