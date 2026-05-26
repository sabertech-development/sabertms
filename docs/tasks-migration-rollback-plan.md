# Tasks migration rollback plan

This plan covers rollback and forward-fix decisions for the Tasks schema family before production release. It adds no runtime route and does not authorize any STLoads board mutation.

## Scope

The rollback scope includes task tables, task indexes, task templates, task recurrence, task comments, task attachments, and task notifications:

- `0005_search_indexes.sql`: creates the base `tasks` table as part of the original search schema.
- `0027_task_table_columns.sql`: adds task priority, queue, source, and creator columns plus supporting indexes.
- `0034_task_comments.sql`: creates `task_comments` and comment indexes.
- `0035_task_query_indexes.sql`: adds task list, unassigned, escalation, related-record, and STLoads-source query indexes.
- `0051_task_saved_view_indexes.sql`: adds saved-view and SLA task indexes.
- `0037_task_templates.sql`: creates `task_templates` and template indexes.
- `0038_task_recurrences.sql`: creates `task_recurrences`, `task_recurrence_generations`, and recurrence indexes.
- `0042_task_in_app_notifications.sql`: creates `task_notifications` and notification indexes.
- `0043_task_mentions.sql`: creates task mention records tied to task comments.
- `0045_task_attachments.sql`: creates `task_attachments` and attachment indexes.

## Affected routes

Any rollback or forward fix must verify the affected routes before traffic is restored:

- `GET /api/tasks`
- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/templates`
- `POST /api/tasks/templates`
- `GET /api/tasks/recurrences`
- `POST /api/tasks/recurrences`
- `GET /api/tasks/notifications`
- `GET /api/tasks/:id/attachments`
- `POST /api/tasks/:id/attachments`
- `GET /api/dashboard/export?section=tasks`

## Rollback policy

Use forward fix preferred for additive columns, indexes, route contract defects, and query plan regressions when the live application still reads or writes the schema. Do not run destructive rollback SQL while the active Code Engine revision depends on the changed task schema.

For task indexes, use `docs/migration-rollbacks/0035_task_query_indexes.sql` and `docs/migration-rollbacks/0051_task_saved_view_indexes.sql` only after confirming the application remains compatible without those indexes. Index rollback may degrade query latency; record query-plan evidence and run task list/export smoke checks afterward.

For task tables that hold operator-entered or system-generated records, rollback is data-affecting. Before dropping or truncating any task table, stop writes, move traffic to a compatible revision, export or preserve required rows, confirm backup restore required conditions with the database owner, and record a restore point. This applies to `tasks`, `task_comments`, `task_templates`, `task_recurrences`, `task_recurrence_generations`, `task_notifications`, task mention records, and `task_attachments`.

## Irreversible migration steps

The irreversible migration steps are any operation that deletes task rows, task comments, task templates, recurrence definitions, generated recurrence links, task notifications, task mentions, attachment metadata, or audit evidence without a verified backup restore path. A rollback that removes generated task records can also orphan related load, document, tracking, accounting, or STLoads-source follow-up context. Treat these operations as production blockers unless the release owner, database owner, and business owner approve the data disposition.

## Verification

Run migration verification before deployment and again after rollback or forward fix:

- Confirm all task migrations are applied in order and no partially applied task migration remains.
- Confirm company scope verification on task list, detail, comments, templates, recurrences, notifications, attachments, and export routes.
- Confirm permissions, CSRF, idempotency, rate limits, and audit behavior on task create, update, comment, template, recurrence, notification, attachment, and export workflows.
- Confirm archived, completed, cancelled, and active task rows still follow the documented archive-scope behavior.
- Confirm task query plans remain within the accepted target after any index rollback or forward fix.
- Confirm smoke checks cover authenticated `/tasks`, `GET /api/tasks`, task create, assign, comment, complete, reopen, export, and unauthenticated rejection.

Record the migration id, route family, rollback owner, database restore point, Code Engine revision, verification commands, result status, and any preserved data location. Do not record credentials, session tokens, customer-sensitive task text, contact details, rates, restricted notes, or attachment contents.

STLoads remains the loadboard of record. Task migration rollback work may preserve or remove Saber TMS follow-up task records that reference STLoads source metadata, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.
