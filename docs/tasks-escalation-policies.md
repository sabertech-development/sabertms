# Tasks Escalation Policies

Tasks escalation policies Define escalation rules by priority, queue, type, due date, and SLA state. Policies are company-scoped Saber TMS workflow records for task pressure management.

## Routes

```text
GET /api/tasks/escalation-policies
POST /api/tasks/escalation-policies
PATCH /api/tasks/escalation-policies/:id
DELETE /api/tasks/escalation-policies/:id
POST /api/tasks/escalations/run-due
GET /api/tasks/:id/escalations
POST /api/tasks/:id/escalations
```

Policy management and manual escalation require `tasks.escalate`, `tasks.admin`, or `search.admin`, company scope, `x-sabertms-csrf: tasks.v1` on writes, and the Tasks escalation/write controls.

## Policy Matching

Escalation policies match priority, queue, task type, due date, and SLA state. A matching policy can Escalate to configured users or queues. Due escalation runs are explicit through `POST /api/tasks/escalations/run-due`.

## History

Record escalation history in `task_escalation_history`. Policy changes write `task_escalation_policy_create`, `task_escalation_policy_update`, and `task_escalation_policy_delete`. Generated and manual escalations write `task_escalation_created`.

## Duplicate Control

Prevent repeated duplicate escalations for the same condition with a unique `(company_name, task_id, condition_key)` history constraint. Duplicate attempts return or record `task_escalation_duplicate` without creating another history row.

## STLoads Boundary

STLoads remains the loadboard of record. Escalation policies may route local Saber TMS follow-up work for STLoads exceptions to users or queues, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
