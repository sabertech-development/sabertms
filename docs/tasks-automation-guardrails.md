# Tasks automation guardrails

Tasks automation guardrails define the required controls for any automated task creation, automated task updates, automated summaries, or automated recommendations in the Saber TMS task workflow. STLoads remains the loadboard of record; automation guardrails may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This policy adds no runtime route. No new backend route is introduced for v1 task automation guardrails; automation evidence and operator actions use existing task list, task create, task update, comment, escalation, activity, and export routes until a dedicated automation endpoint is approved.

Covered routes:

- `GET /api/tasks`
- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `POST /api/tasks/:id/escalations`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`

No new STLoads route and no STLoads mutation is introduced.

## Evidence requirements

Every automation result must carry source links, confidence indicators, and audit records before it is shown to an operator or used by a workflow. Required metadata fields:

- `confidence_score`
- `source_route`
- `source_record_id`
- `recommendation_id`
- `policy_id`

Source links must resolve to company-scoped records visible to the current operator. Confidence indicators must be displayed as operational evidence, not as permission to mutate workflow state. Audit records must include actor or service identity, company, route, operation, recommendation id, policy id, source route, source record id, before state where available, after state where proposed, timestamp, correlation id, and sanitized failure reason when applicable.

## Human override

Automation may draft task rows, updates, summaries, or recommendations, but a human override must be available anywhere automation affects operator workflow. An authorized user must be able to accept, reject, edit, or supersede automation results without losing the original audit evidence.

Automation-created recommendations must remain recommendations until accepted by an authorized operator or an explicit approved policy allows the mutation. Rejected recommendations must stay visible in activity or audit evidence with the rejection reason and reviewer identity.

## Explicit policy controls

Prevent automation from completing, deleting, exporting, or escalating tasks without explicit policy.

Baseline prohibitions:

- No autonomous complete
- No autonomous delete
- No autonomous export
- No autonomous escalation

An explicit policy must name the allowed operation, route, role or service identity, company scope, required confidence threshold, source record requirements, audit operation, rollback or correction path, and monitoring owner. Missing, disabled, expired, or mismatched policy state must deny the automation result before mutation and record `task_automation_policy_denied`.

## Audit operations

Stable automation audit operation names:

- `task_automation_recommendation_created`
- `task_automation_recommendation_accepted`
- `task_automation_recommendation_rejected`
- `task_automation_override`
- `task_automation_failure`
- `task_automation_policy_denied`

Failures and rejected recommendations must be logged with sanitized evidence. Failure logging must capture provider, policy, route, source record, retry state, confidence score when available, denial reason, and whether the result was shown to an operator. Failed automation may create supervisor review context, but it must not complete, delete, export, escalate, or mutate tasks without an explicit approved policy and permissioned operator action.

## Visual contract

The `/tasks` workspace must keep the enterprise task table contract: compact rows, stable filters, durable source links, explicit confidence evidence, visible audit status, and no placeholder automation output. Browser code must not invent tasks, comments, summaries, recommendations, confidence values, or STLoads state. All automation-visible rows must come from backend task data or pending optimistic rows created by the current authenticated session and reconciled with backend response data.

Production readiness is blocked until source links, confidence indicators, audit records, human override, explicit policy controls, failure logging, rejected recommendation handling, route documentation, and the STLoads boundary all have fresh verification evidence.
