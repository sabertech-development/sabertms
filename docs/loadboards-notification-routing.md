# Load Boards Notification Routing

Document: `docs/loadboards-notification-routing.md`

Notify owner, dispatcher, manager, tracking, billing, document owner, customer team, or support on booking, failure, stale post, withdrawal, dispute, provider outage, and approval events where configured.

This adds no backend route. Notification routing uses existing Load Boards notification, preferences, task, carrier response, event, and audit routes.

## Route Surface

- `GET /api/loadboard/loads/notifications`
- `GET /api/loadboard/loads/notifications/preferences`
- `PUT /api/loadboard/loads/notifications/preferences`
- `POST /api/loadboard/loads/:id/notifications`
- `GET /api/loadboard/stloads/events`
- `POST /api/dashboard/actions/create-task`

## Routing Rules

Respect notification preferences, customer profile rules, quiet hours where configured, and redaction contracts. Routing may suppress delivery during quiet hours, escalate when configured, retry failed delivery with idempotency, and record redacted failure evidence.

Coverage must include notification routing, preference suppression, escalation, redaction, retry handling, failed delivery, and audit events.

Audit events are `loadboard_notification_routed`, `loadboard_notification_delivery_failed`, and `loadboard_notification_suppressed`.

STLoads remains the load board of record.
