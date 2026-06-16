# Tracking notifications

Tracking notifications route visibility events to the right operational recipients while preserving customer visibility and redaction policy.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Notify owner, dispatcher, customer team, carrier, manager, billing, documents, or support on stale update, late risk, missed check-in, arrival, departure, delivered, exception, and provider outage events.

Respect notification preferences, customer visibility rules, quiet hours where configured, and redaction contracts.

## Route coverage

Notifications use existing routes:

- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/escalate`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/suppress`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Recipients include owner, dispatcher, customer team, carrier, manager, billing, documents, and support. Events include stale update, late risk, missed check-in, arrival, departure, delivered, exception, and provider outage.

## Test coverage

Tests cover notification routing, preference suppression, escalation, redaction, retry handling, failed delivery, and audit events.

Preference suppression respects quiet hours where configured, recipient opt-outs, do-not-contact controls, customer visibility rules, and duplicate recent notifications. Failed delivery supports retry, suppress, and escalate actions.

## Audit

Notification audit events include:

- `tracking_notification_routed`
- `tracking_notification_delivery_failed`
- `tracking_notification_suppressed`

Audit summaries include actor or system source, company, load id, event type, recipient class, redaction state, preference decision, retry count, failure id, timestamp, and correlation id when available.
