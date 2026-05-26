# Tasks Assignment Rules

Tasks assignment rules Route new tasks to a default queue or owner by task type, source, customer, lane, or related entity. Rules are company-scoped backend records used by `POST /api/tasks` when the create request does not explicitly provide an owner or queue.

## Routes

```text
GET /api/tasks/assignment-rules
POST /api/tasks/assignment-rules
PATCH /api/tasks/assignment-rules/:id
DELETE /api/tasks/assignment-rules/:id
POST /api/tasks
```

`GET /api/tasks/assignment-rules` lists rules for the authenticated company only. Mutation routes require `tasks.rules`, `tasks.admin`, or `search.admin`, the `x-sabertms-csrf: tasks.v1` header, company scope, and the Tasks write rate-limit bucket.

## Matching

Rules may match task type, source, customer, lane, or related entity. The first active matching rule by priority wins. Rule assignment validates any default owner against the current company before use so a rule cannot assign work outside the tenant.

If no rule matches, `POST /api/tasks` must Fall back to an unassigned queue by setting the queue to `unassigned` and leaving the owner empty. Explicit owner or queue values in the create request take precedence after validation.

## Auditing

Audit rule creation, update, and deletion through the task audit sink with operations `task_assignment_rule_create`, `task_assignment_rule_update`, and `task_assignment_rule_delete`. Audit snapshots include the rule id, match fields, default owner, default queue, active state, actor route, company, and correlation id.

## STLoads Boundary

STLoads remains the loadboard of record. Assignment rules may route Saber TMS follow-up tasks for STLoads exceptions to queues or owners, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
