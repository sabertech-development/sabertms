# Tasks operator acceptance script

Tasks operator acceptance script defines the production acceptance walk-through for dispatcher and supervisor task workflows. STLoads remains the loadboard of record; acceptance steps may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This script adds no runtime route. No new backend route is introduced for operator acceptance; the script verifies existing task, dashboard compatibility, escalation, bulk, export, activity, and session routes.

Covered routes:

- `GET /api/auth/session`
- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `POST /api/tasks/:id/escalations`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export?section=tasks`

No new STLoads route and no STLoads mutation is introduced.

## Acceptance controls

Run this script with approved test-company records and production-like operator roles. No demo records, placeholder tasks, browser-invented rows, fake comments, fake audit rows, or fabricated STLoads state may be used. No browser-invented rows may be used as acceptance evidence.

Required evidence for each step:

- tester
- role
- company
- route
- request identifier or screen evidence
- expected result
- actual result
- audit verification route
- pass/fail decision
- follow-up owner for failures

The `/tasks` visual contract must remain intact: compact task table, backend-owned rows, stable filters, route-owned empty/error states, permission-aware controls, and no browser-invented rows.

## Dispatcher workflow

1. Verify dispatcher session with `GET /api/auth/session`.
   - expected result: dispatcher is authenticated, company-scoped, and has the task permissions required for create task, assign, comment, complete, and reopen where role policy allows.

2. Load the task workspace with `GET /api/dashboard/tasks` and `GET /api/tasks`.
   - expected result: rows are company-scoped, compact, backend-owned, and no placeholder records appear.

3. Create task with `POST /api/tasks`.
   - expected result: created task appears in `GET /api/tasks`, includes company scope, source link, owner or queue, priority, status, and activity/audit evidence.

4. Assign the task through `PATCH /api/tasks/:id`.
   - expected result: owner or queue updates persist, unauthorized assignees fail, and the task remains visible in the dispatcher workflow.

5. Add comment with `POST /api/tasks/:id/comments`, then read `GET /api/tasks/:id/comments`.
   - expected result: comment appears with author, timestamp, redacted body where required, and no cross-company comment data.

6. Complete the task through `PATCH /api/tasks/:id`.
   - expected result: status moves to completed only when lifecycle rules allow, active queue views exclude the completed task by default, and `GET /api/tasks/:id/activity` records the status change.

7. Reopen the task through `PATCH /api/tasks/:id`.
   - expected result: status returns to open or another approved active state, completion metadata is cleared or superseded according to the task lifecycle contract, and audit verification is visible.

## Supervisor workflow

1. Verify supervisor session with `GET /api/auth/session`.
   - expected result: supervisor is authenticated, company-scoped, and has permissions for review, assign, bulk update, escalation, export, and audit verification where role policy allows.

2. Review the task in `GET /api/tasks/:id` and `GET /api/tasks/:id/activity`.
   - expected result: supervisor sees route-owned detail and activity without restricted cross-company data.

3. Escalate the task with `POST /api/tasks/:id/escalations`.
   - expected result: escalation is permission-gated, idempotent where applicable, visible in task activity, and does not mutate STLoads.

4. Bulk update selected tasks with `POST /api/dashboard/bulk`.
   - expected result: only selected company-scoped tasks update, partial failures are reported per task, unsafe actions require confirmation, and bulk audit evidence is present.

5. Export task evidence with `GET /api/dashboard/export?section=tasks`.
   - expected result: export is permission-gated, capped, redacted, audited, and contains only company-scoped task records.

6. Complete audit verification with `GET /api/tasks/:id/activity`.
   - expected result: create, assign, comment, escalate, complete, reopen, bulk update, and export evidence can be traced to route, actor, timestamp, company, and redacted before/after state where applicable.

## business acceptance before production release

Business acceptance before production release is required after dispatcher workflow and supervisor workflow evidence is captured.

Required signoffs:

- dispatcher acceptance
- supervisor acceptance
- business owner signoff
- engineering owner signoff
- release owner signoff

Each signoff must cite the evidence packet, route coverage, failed or deferred steps, accepted risks, and the decision to approve or block production release.

## Failure handling

Any failed step blocks business acceptance unless the release owner, engineering owner, and business owner approve a documented exception. Exceptions must name the route, user impact, company scope impact, visual contract impact, STLoads impact, mitigation, owner, and expiry date.

STLoads remains the loadboard of record. Operator acceptance may confirm that Tasks surfaces STLoads-origin context, but it must not treat local task completion, escalation, export, or bulk update as STLoads publication, withdrawal, closeout, requeue, booking, chat, or marketplace mutation.
