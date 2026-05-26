# Tasks Dependency And Blocking Logic

Tasks dependency and blocking logic lets operators Allow a task to block another task or load workflow step. Dependency records are company-scoped Saber TMS task workflow state and are read by the task inspector.

## Routes

```text
GET /api/tasks/:id/dependencies
POST /api/tasks/:id/dependencies
DELETE /api/tasks/:id/dependencies/:dependency_id
PATCH /api/tasks/:id
```

`GET /api/tasks/:id/dependencies` returns active and resolved relationships for the selected task. `POST /api/tasks/:id/dependencies` creates a dependency on another task or a related entity step. `DELETE /api/tasks/:id/dependencies/:dependency_id` resolves a dependency without deleting audit history.

## Inspector Relationships

Show blocked and blocking relationships in the inspector from backend dependency rows only. Do not invent blocked rows or placeholder related workflows. Task-to-task dependencies reference company-scoped task ids; workflow dependencies reference a related entity type and id.

## Completion Guard

Prevent completion rules from being bypassed when a hard dependency is open. `PATCH /api/tasks/:id` rejects completion with `blocked_by_open_dependency` while an active `blocks_completion` dependency points at an open blocker task.

## Validation

Dependency writes reject invalid references and dependency cycles. A task cannot depend on itself, cannot depend on a cross-company task, and cannot create a cycle through active task dependencies. Tests cover dependency cycles and invalid references through the backend source contract.

## Audit

Dependency creation and resolution write task audit events `task_dependency_create` and `task_dependency_delete` with the task id, dependency id, blocker task or related entity, dependency kind, actor, route, company, and correlation id.

## STLoads Boundary

STLoads remains the loadboard of record. Task dependencies may block local Saber TMS follow-up work for STLoads exceptions, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
