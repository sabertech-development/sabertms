# Tasks in-app notifications

Saber TMS task notifications are local workflow records. STLoads remains the loadboard of record; in-app task notifications must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

GET /api/tasks/notifications
PATCH /api/tasks/notifications/:id/read
PATCH /api/tasks/notifications/:id/unread
POST /api/tasks/notifications/run-due

`GET /api/tasks/notifications` returns the authenticated user's company-scoped in-app notification feed. It supports `unread_only` and bounded `limit` query parameters.

`PATCH /api/tasks/notifications/:id/read` marks one notification read for the authenticated recipient. `PATCH /api/tasks/notifications/:id/unread` marks it unread. Both writes require `x-sabertms-csrf: tasks.v1`, company scope, and task permissions.

`POST /api/tasks/notifications/run-due` generates due-soon notifications for assigned users whose open tasks are due within 24 hours.

## Behavior

Notify assigned users when tasks are created, reassigned, commented on, escalated, completed, reopened, or due soon. Mark notifications read and unread. Link notifications directly to the task inspector through `route_target`.

Avoid duplicate notification spam with a unique `(company_name, task_id, recipient_user_id, kind, dedupe_key)` key. Notification creation respects in-app user preferences and company notification controls from the task notification preferences contract.

Notification writes record `task_notification_created`, `task_notification_mark_read`, and `task_notification_mark_unread` audit operations. Duplicate inserts are suppressed as `task_notification_duplicate_suppressed`.
