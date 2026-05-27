# Load Boards Notification Preferences

Document: `docs/loadboards-notification-preferences.md`

Load Boards notification preferences define backend-owned recipient defaults for board notifications. Backend contract `load_board_notification_preferences(` owns the recipient roles, enabled notification kinds, and audit events.

This adds no backend route. Preferences use the existing load notification preference routes.

## Route Surface

- `GET /api/loadboard/loads/notifications/preferences`
- `PUT /api/loadboard/loads/notifications/preferences`
- `GET /api/loadboard/loads/notifications`

## Recipient Defaults

| Recipient | Default kinds |
| --- | --- |
| dispatcher | `loadboard_carrier_message`, `loadboard_failure`, `loadboard_stale_status`, `loadboard_reconciliation_issue` |
| load owner | `loadboard_posted_load_offer`, `loadboard_booking`, `loadboard_approval_decision`, `loadboard_reconciliation_issue` |
| manager | `loadboard_approval_request`, `loadboard_approval_decision`, `loadboard_dangerous_override_requested` |
| accounting | `loadboard_booking`, `loadboard_reconciliation_issue`, `loadboard_failure` |
| admin | `loadboard_failure`, `loadboard_webhook_error`, `loadboard_reconciliation_issue`, `loadboard_dangerous_override_requested` |
| support | `loadboard_webhook_error`, `loadboard_failure`, `loadboard_reconciliation_issue` |

Audit events are `loadboard_notification_preferences_read`, `loadboard_notification_preferences_updated`, and `loadboard_notification_preferences_suppressed`.

Preferences must respect company scope, authenticated user permissions, quiet hours, disabled channels, and company-wide notification controls. The browser must render only backend-owned preference state and must not invent recipient defaults.

STLoads remains the load board of record. Saber TMS owns local notification preference state, route documentation, and operator-safe labels.
