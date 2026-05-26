# Tasks external notification channels

Saber TMS task notifications are local workflow delivery records. STLoads remains the loadboard of record; external notification delivery must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

GET /api/tasks/notifications/external-deliveries
GET /api/tasks/notification-preferences
PUT /api/tasks/notification-preferences
GET /api/tasks/notifications
POST /api/tasks/notifications/run-due

`GET /api/tasks/notifications/external-deliveries` returns the authenticated user's company-scoped external notification delivery records. It supports bounded `limit` plus optional `status` and `channel` filters.

## Requirements

Support email, SMS, and webhook notification channels where enabled.

Respect user preferences, company controls, and quiet hours.

Redact restricted task fields from outbound notifications.

Audit notification delivery attempts and failures.

## Delivery Rules

Email delivery is queued when the recipient has email notifications enabled. SMS delivery is queued when the recipient has SMS notifications enabled. Webhook delivery is queued only when company notification controls leave at least one notification category enabled.

Quiet hours suppress external delivery rows with `status = suppressed` while preserving audit evidence. Queued delivery rows include redacted payload fields only, task inspector route targets, notification kind, channel, and `tasks.v1` contract metadata.

Delivery audit operations are `task_notification_delivery_attempt`, `task_notification_delivery_suppressed`, and `task_notification_delivery_failed`. Provider execution is intentionally separated from task mutation routes so external channel failure does not mutate STLoads board state.
