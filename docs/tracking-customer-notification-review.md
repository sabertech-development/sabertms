# Tracking Customer Notification Review

Tracking customer notification review ensures configured outbound customer updates are previewed, redacted, approved, and auditable before sending.

Preview outbound customer updates for delay, exception, ETA change, appointment change, delivered state, and missed check-in before sending where configured. Show exactly what the customer will see and redact internal notes, precise coordinates, contacts, cost data, confidence scores, and provider payloads.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/notification-failures/:failure_id/suppress`
- `GET /api/loadboard/loads/:id/tracking/events`

Test coverage includes preview rendering, approval/send workflow, redaction, notification suppression, failed delivery, permissions, and audit events. Preview rendering must show exactly what the customer will see, including ETA, appointment, delay, exception, delivered, or missed-check-in wording after customer visibility rules are applied.

Review rules:
- Approval/send workflow must require permission and a current preview where configured.
- Notification suppression must record reason, actor, and scope.
- Failed delivery must offer safe retry or escalation without exposing provider payloads.
- Redaction must remove internal notes, precise coordinates, contacts, cost data, confidence scores, provider payloads, and restricted customer data.

Audit events include `tracking_customer_notification_previewed`, `tracking_customer_notification_approved`, and `tracking_customer_notification_suppressed`. Audit evidence must include actor, company id, load id, recipient class, message type, preview hash, redaction summary, delivery state, failure id where present, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
