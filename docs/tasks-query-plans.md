# Tasks Query Plans

Run these checks against staging or a local database with representative task volume after `0035_task_query_indexes.sql` and `0051_task_saved_view_indexes.sql` are applied:

```sql
explain (analyze, buffers)
```

## Expected Route Coverage

`GET /api/tasks`

Uses the company-prefixed task query indexes for the dedicated task list route. Status filters use `tasks_query_company_status_updated_idx`; priority filters use `tasks_query_company_priority_updated_idx`; owner filters use `tasks_query_company_owner_updated_idx`; queue filters use `tasks_query_company_queue_updated_idx`; due and SLA due-window filters use `tasks_query_company_due_updated_idx`; type filters use `tasks_query_company_type_updated_idx`; related entity filters use `tasks_query_company_related_updated_idx`; source and related reference filters can use `tasks_query_company_source_ref_updated_idx`; default updated sorting and stable pagination use `tasks_query_company_updated_idx`. Open, overdue, unassigned, and escalated saved views should use `tasks_query_open_idx`, `tasks_query_overdue_idx`, `tasks_query_unassigned_idx`, and `tasks_query_escalated_idx` when the planner selects the partial predicate. SLA-specific overdue and stale views use `tasks_query_sla_overdue_idx` and `tasks_query_sla_stale_idx`; common saved views use `tasks_query_saved_view_my_open_idx` for assigned open work and `tasks_query_saved_view_stloads_issues_idx` for STLoads-origin issue work.

`GET /api/tasks/:id`

Uses the task primary key for the id lookup and the existing company predicate for tenant safety. The route should not fall back to a cross-company scan.

`GET /api/tasks/:id/comments`

Uses the task id/company existence check plus `task_comments_company_task_created_idx` from `0034_task_comments.sql` for comment ordering. The route remains scoped to the authenticated company.

`GET /api/tasks/:id/activity`

Uses the same task id/company lookup as detail until durable task activity rows are introduced. Future activity storage must add a company/task/time index before returning persisted activity rows.

`POST /api/tasks`

Writes through the task table and benefits from the company/status/owner/due/updated indexes immediately after insert for refreshed task lists. This route must not create or mutate STLoads board rows.

`PATCH /api/tasks/:id`

Uses the task id/company/current `updated_at` write guard and updates indexed status, priority, owner, queue, due date, type, related entity, and updated timestamp values. Watch write latency after this migration because every task update may maintain several secondary indexes.

`POST /api/tasks/:id/comments`

Uses the parent task id/company/current `updated_at` guard and `task_comments_company_task_created_idx` for subsequent comment reads. Comment inserts must not mutate STLoads board rows.

## Migration

The dedicated task index set is defined in `0035_task_query_indexes.sql` and `0051_task_saved_view_indexes.sql`. Rollback is limited to dropping the indexes named in `docs/migration-rollbacks/0035_task_query_indexes.sql` and `docs/migration-rollbacks/0051_task_saved_view_indexes.sql` if write latency or query plans regress.

STLoads remains the loadboard of record. These indexes only improve Saber TMS task workflow reads and writes; they do not publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
