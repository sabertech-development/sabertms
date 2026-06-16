# Tracking stale update detection

Tracking stale update detection determines when a load needs operator follow-up because visibility evidence is older than the required cadence.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Support customer, carrier, lane, facility, equipment, team, and load-specific tracking cadence rules.

Escalate stale updates with owner, due time, next safe action, notification routing, and task creation where configured.

## Route coverage

Stale detection uses existing routes:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/tasks`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/check-calls`

Cadence rules are evaluated in company scope and may vary by customer, carrier, lane, facility, equipment, team, and load. The next safe action can be manual check call, carrier update request, customer update preview, task creation, or escalation.

## Test coverage

Tests cover cadence matching, stale detection, escalation, task creation, notification suppression, permissions, and tenant isolation.

Notification suppression respects customer visibility, quiet hours where configured, do-not-contact state, already-open tasks, and permission-denied recipients. Tenant isolation prevents cadence rules from another company from affecting stale state.

## Audit

Stale detection audit events include:

- `tracking_stale_update_detected`
- `tracking_stale_update_escalated`
- `tracking_stale_update_task_created`
- `tracking_stale_update_notification_suppressed`

Audit summaries include actor or system source, company, load id, cadence rule, owner, due time, next safe action, task id when created, notification decision, timestamp, and correlation id when available.
