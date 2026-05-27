# Load Boards Notification Rules

Document: `docs/loadboards-notification-rules.md`

Load Boards notification rules define the board events that create local Saber TMS notification evidence. Backend contract `load_board_notification_rules(` owns the rule labels, notification kinds, default recipients, and audit events.

This adds no backend route. Notification rules apply to existing Load Boards notification feeds, handoff reads, webhook events, sync errors, and local follow-up task creation.

## Route Surface

- `GET /api/loadboard/loads/notifications`
- `GET /api/loadboard/loads/notifications/preferences`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `POST /api/dashboard/actions/create-task`

## Rules

| Rule | Kind | Default recipient |
| --- | --- | --- |
| posted load offer | `loadboard_posted_load_offer` | load owner |
| carrier message | `loadboard_carrier_message` | dispatcher |
| booking | `loadboard_booking` | load owner |
| failure | `loadboard_failure` | dispatcher |
| stale status | `loadboard_stale_status` | dispatcher |
| webhook error | `loadboard_webhook_error` | support |
| approval request | `loadboard_approval_request` | manager |
| approval decision | `loadboard_approval_decision` | load owner |
| reconciliation issue | `loadboard_reconciliation_issue` | support |

Audit events are `loadboard_notification_rule_matched`, `loadboard_notification_queued`, `loadboard_notification_suppressed`, and `loadboard_notification_failed`.

Notification delivery must respect notification preferences, company scope, recipient permissions, quiet hours, and duplicate suppression. The browser must not invent notification rows or send external notifications outside backend-owned delivery evidence.

STLoads remains the load board of record. Saber TMS owns local notification evidence, route documentation, and operator-safe notification labels.
