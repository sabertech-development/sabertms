# Tasks notification preferences

Saber TMS task notifications are local task workflow signals. STLoads remains the loadboard of record; these preferences must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Routes

GET /api/tasks/notification-preferences
PUT /api/tasks/notification-preferences

`GET /api/tasks/notification-preferences` returns the authenticated user's task notification preferences, company notification controls, effective enabled notification kinds, and channel readiness.

`PUT /api/tasks/notification-preferences` stores preferences per user and returns the normalized record. Writes require authentication, company scope, `tasks.notifications` permission, `x-sabertms-csrf: tasks.v1`, and the Tasks write rate-limit bucket. Reads require the same permission and the Tasks read rate-limit bucket.

## Preference Model

Users can configure notification delivery for assignments, mentions, due-soon tasks, overdue tasks, comments, escalations, and queue changes. Preferences include in-app, email, and SMS channel flags, optional quiet hours, optional timezone, and enabled notification kinds.

Respect company-level notification controls.

Store preferences per user.

Company controls can disable each notification kind across the tenant. Effective notification kinds are the user's enabled kinds filtered through company controls. This keeps notification settings permission-aware and prevents a user from enabling a notification category the company has disabled.

## Audit

Preference writes record `task_notification_preferences_update` with before and after preference state plus company controls. Audit entries use the `tasks` scope and `saber_tms` source.
