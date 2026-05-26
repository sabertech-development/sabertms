# Tasks duplicate detection

Detect duplicate active tasks by company, task type, source, related entity, blocker category, and normalized title before new work is inserted.

## Routes

- Create route: `POST /api/tasks`
- Import validation route: `POST /api/tasks/import/validate`
- Task-owned search route for create warnings: `GET /api/tasks`
- Compatibility search route for create warnings: `GET /api/dashboard/tasks`
- Browser route: `/tasks`

## Contract

`POST /api/tasks` checks for an unresolved task in the same company with the same task type, source, related entity, blocker category, and normalized title. Active means any task whose status is not `completed` or `cancelled`. A duplicate create returns `409` with `duplicate_active_task` before the insert, notification, or audit side effects.

Warn users before creating likely duplicates by searching the task-owned list route with the same company-scoped filters and showing only backend-owned task rows. The browser must not invent placeholder duplicate rows.

Prevent integrations from creating duplicate active tasks for the same unresolved condition by applying the same duplicate key to task creation paths and source-specific workflows before inserting a new active task. Import validation stays validation-only and must report duplicate row risk without unsafe partial creates.

Allowed non-duplicates include completed or cancelled tasks, different companies, different task types, different sources, different related entities, different blocker categories, or materially different normalized titles.

STLoads remains the loadboard of record. Duplicate detection protects local Saber TMS task workflow rows only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
