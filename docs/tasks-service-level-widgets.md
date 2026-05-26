# Tasks service-level dashboard widgets

Show overdue tasks, due-today tasks, unassigned high-priority tasks, escalated tasks, blocked tasks, and queue backlog in the `/tasks` workspace.

Route:

- `GET /api/tasks/service-level-widgets`

Drive widgets from backend aggregates. The route reads active task rows for the authenticated company, excludes completed/cancelled/closed work, joins escalation and dependency state for escalated and blocked counts, and returns one compact widget contract per service-level bucket.

Link each widget to a filtered task view. Widget `route_target` values point back to `/tasks` filters such as `due=overdue`, `due=today`, `priority=high`, `escalation=escalated`, `status=blocked`, and the highest-backlog queue.

Hide widgets the user cannot access. The backend requires task read permission and company scope, while the browser only requests and renders widgets for users who can read/filter Tasks.

STLoads remains the loadboard of record. Service-level widgets count local Saber TMS task workflow pressure only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
