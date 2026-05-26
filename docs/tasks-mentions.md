# Tasks mentions

Saber TMS task mentions are comment-scoped collaboration records. STLoads remains the loadboard of record; mentions must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

POST /api/tasks/:id/comments
GET /api/tasks/notifications

Task mentions are created through the existing task comment route. `POST /api/tasks/:id/comments` parses `@email` tokens from the comment body, validates that every mentioned user is visible within the authenticated company boundary, stores durable mention rows, creates in-app mention notifications, and audits mention creation.

Mention notifications are read through `GET /api/tasks/notifications` and use the existing notification feed/read-state routes.

## Behavior

Support mentioning users in task comments. Restrict mentions to users visible within the company boundary. Notify mentioned users. Audit mention creation.

Invalid mention tokens return `invalid_task_mention`. Mentions that do not resolve to a same-company user return `task_mention_visibility_forbidden`; the comment is rejected instead of creating a partial unsafe comment.
