# Tasks Escalation Policies

Define escalation rules by priority, queue, type, due date, and SLA state, plus customer tier, customer risk, customer id, response windows, notification recipients, and supervisor routing. Tasks escalation policies are company-scoped Saber TMS workflow records for task pressure management.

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

Policy management and manual escalation require `tasks.escalate`, `tasks.admin`, or `search.admin`, company scope, `x-sabertms-csrf: tasks.v1` on writes, and the Tasks escalation/write controls. Customer-specific fields are `match_customer_id`, `match_customer_tier`, `match_customer_risk`, `response_window_minutes`, `notification_recipient_user_ids`, `supervisor_user_id`, and `restricted_visibility`.

## Policy Matching

Escalation policies match priority, queue, task type, due date, SLA state, customer id, customer tier, and customer risk. A matching policy can Escalate to configured users or queues, plus supervisors and notification recipients. Due escalation runs are explicit through `POST /api/tasks/escalations/run-due`.

## Customer Rules

VIP, strategic, restricted, and high-risk customer escalation paths are represented by customer profile rows in `task_customer_escalation_profiles` and policy match fields on `task_escalation_policies`. Response windows use `response_window_minutes` and default to stricter handling for restricted, high-risk, VIP, and strategic customers. Restricted customer policies set `restricted_visibility` so route consumers know customer-specific details must be redacted outside supervisor, admin, or explicitly permitted contexts.

Customer-specific escalation rules apply consistently to task queues, detail and escalation history, Command Center and Dashboard task consumers, notifications, exports, and shift handoff because all of those surfaces read the same company-scoped Tasks route state and escalation history. Matching rules write `task_escalation_created`; duplicate matches use the existing history uniqueness rule.

## History

Record escalation history in `task_escalation_history`. Policy changes write `task_escalation_policy_create`, `task_escalation_policy_update`, and `task_escalation_policy_delete`. Generated and manual escalations write `task_escalation_created`. Customer-specific escalation notices fan out to the configured escalation user, supervisor, and notification recipients while respecting task notification preferences.

## Duplicate Control

Prevent repeated duplicate escalations for the same condition with a unique `(company_name, task_id, condition_key)` history constraint. Duplicate attempts return or record `task_escalation_duplicate` without creating another history row.

## STLoads Boundary

STLoads remains the loadboard of record. Escalation policies may route local Saber TMS follow-up work for STLoads exceptions to users or queues, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
