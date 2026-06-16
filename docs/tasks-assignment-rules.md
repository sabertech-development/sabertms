# Tasks Assignment Rules

Tasks assignment rules Route new tasks to a default queue or owner by task type, source, customer, lane, or related entity. Rules are company-scoped backend records used by `POST /api/tasks` when the create request does not explicitly provide an owner or queue.

## Routes

```text
GET /api/tasks/assignment-rules
POST /api/tasks/assignment-rules
PATCH /api/tasks/assignment-rules/:id
DELETE /api/tasks/assignment-rules/:id
POST /api/tasks
POST /api/tasks/reassign-deactivated-users
```

`GET /api/tasks/assignment-rules` lists rules for the authenticated company only. Mutation routes require `tasks.rules`, `tasks.admin`, or `search.admin`, the `x-sabertms-csrf: tasks.v1` header, company scope, and the Tasks write rate-limit bucket.

## Matching

Rules may match task type, source, customer, lane, or related entity. The first active matching rule by priority wins. Rule assignment validates any default owner against the current company before use so a rule cannot assign work outside the tenant.

If no rule matches, `POST /api/tasks` must Fall back to an unassigned queue by setting the queue to `unassigned` and leaving the owner empty. Explicit owner or queue values in the create request take precedence after validation.

## Deactivated User Reassignment

`POST /api/tasks/reassign-deactivated-users` detects open company-scoped tasks whose assigned owner is deactivated, removed, or no longer has Tasks/Search read, update, assign, or admin permission, including suspended users. The route requires an authenticated Saber session, company scope, `tasks.assign`, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, and the Tasks write rate-limit bucket.

The request accepts `reason`, optional `fallback_owner_id`, optional `fallback_queue`, and optional `limit` from 1 to 500. Reassignment uses this fallback order: latest assignment-history backup owner, latest assignment-history supervisor, configured supervisor, request fallback owner, configured company fallback owner from `task_reassignment_fallbacks`, then fallback queue or `unassigned`. Every owner target must be active, in the same company, and still permissioned for task work.

Successful changes update `tasks.assigned_user_id` and queue, return assignment records, create assignment notifications for new owners, and write audit operation `task_deactivated_user_reassignment`. Assignment history reads include both manual `task_assignment_update` rows and automated `task_deactivated_user_reassignment` rows, so queues, detail view, Command Center, Dashboard, exports, and shift handoff can show the same reassignment evidence.

## Auditing

Audit rule creation, update, and deletion through the task audit sink with operations `task_assignment_rule_create`, `task_assignment_rule_update`, and `task_assignment_rule_delete`. Audit snapshots include the rule id, match fields, default owner, default queue, active state, actor route, company, and correlation id.

Automated deactivated-user reassignment writes `task_deactivated_user_reassignment` audit rows with before and after task snapshots, from owner, to owner, from queue, to queue, fallback source, reason, route, actor, and correlation id. Stable errors include invalid reassignment reason, invalid fallback queue, invalid fallback owner, candidate query failure, reassignment update failure, audit failure, and idempotency-store failure.

## STLoads Boundary

STLoads remains the loadboard of record. Assignment rules may route Saber TMS follow-up tasks for STLoads exceptions to queues or owners, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
