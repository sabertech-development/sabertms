# Tasks duplicate detection

Detect duplicate active tasks by company, task type, source, related entity, blocker category, and normalized title before new work is inserted.

## Routes

- Create route: `POST /api/tasks`
- Import validation route: `POST /api/tasks/import/validate`
- Duplicate review route: `POST /api/tasks/:id/duplicate-review`
- Task-owned search route for create warnings: `GET /api/tasks`
- Compatibility search route for create warnings: `GET /api/dashboard/tasks`
- Browser route: `/tasks`

## Contract

`POST /api/tasks` checks for an unresolved task in the same company with the same task type, source, related entity, blocker category, and normalized title. Active means any task whose status is not `completed` or `cancelled`. A duplicate create returns `409` with `duplicate_active_task` before the insert, notification, or audit side effects.

Detect likely duplicate tasks by source record, task type, owner, due time, reference numbers, and open blocker state. The likely duplicate score combines source record match, task type match, owner or queue match, due window match, normalized reference number match, and open blocker category match.

Warn users before creating likely duplicates by searching the task-owned list route with the same company-scoped filters and showing only backend-owned task rows. The browser must not invent placeholder duplicate rows.

Prevent integrations from creating duplicate active tasks for the same unresolved condition by applying the same duplicate key to task creation paths and source-specific workflows before inserting a new active task. Import validation stays validation-only and must report duplicate row risk without unsafe partial creates.

Allow permitted users to merge, link, suppress, or keep duplicates with a reason. `POST /api/tasks/:id/duplicate-review` requires task update permission, Tasks CSRF, idempotency, company scope, and a non-empty reason before recording `task_duplicate_review_merge`, `task_duplicate_review_link`, `task_duplicate_review_suppress`, or `task_duplicate_review_keep`. Invalid decisions return `invalid_task_duplicate_review_decision`; missing reasons return `task_duplicate_review_reason_required`; invalid candidate ids return `invalid_task_duplicate_candidate`.

Allowed non-duplicates include completed or cancelled tasks, different companies, different task types, different sources, different related entities, different blocker categories, or materially different normalized titles.

STLoads remains the loadboard of record. Duplicate detection protects local Saber TMS task workflow rows only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
