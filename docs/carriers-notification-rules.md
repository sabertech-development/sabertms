# Carrier Notification Rules

## Scope

Support notifications for insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold. This notification profile is represented in the frontend by `CarrierNotificationRule`, governed by `CarrierNotificationRulePolicy`, surfaced through `carrier_notification_rule_rows`, and checked by `scripts/carriers-notification-rules-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_notification_rule_store` | Store `rule_key`, `event_type`, `recipient_role`, `routing_target`, `active`, `suppression_key`, `last_notification_state`, and `audit_state`. | `carrier_notification_rule_update_failed` | `carrier_notification_rule_update` |
| `carrier_notification_rule_recipient_routing` | Route notifications by owner, compliance user, accounting user, or dispatcher based on event type and route context. | `carrier_notification_rule_recipient_missing` | `carrier_notification_rule_recipient_resolved` |
| `carrier_notification_rule_duplicate_suppression` | Suppress duplicate active notifications for the same carrier, event type, recipient role, and suppression key. | `carrier_notification_rule_duplicate_suppressed` | `carrier_notification_rule_duplicate_suppressed` |
| `carrier_notification_rule_event_coverage` | Cover insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold events. | `carrier_notification_rule_event_unsupported` | `carrier_notification_rule_event_matched` |
| `carrier_notification_rule_audit` | Audit notification generation, recipient routing, duplicate suppression, queue decisions, task creation, and failures. | `carrier_notification_rule_audit_failed` | `carrier_notification_rule_audit` |

## Routing

Owner recipients handle ownership and onboarding follow-up. Compliance users receive compliance holds, insurance expiration, document requests, and authority-related blockers. Accounting users receive payment hold and rate-related notifications. Dispatchers receive assignment eligibility failures, poor tracking, load assignment messages, and operational follow-up.

## Duplicate Suppression

`carrier_notification_rule_suppresses_duplicate` suppresses a candidate notification when an existing active rule has the same `event_type`, `recipient_role`, and `suppression_key`, and the existing notification state is `active` or `queued`. Suppression writes audit evidence instead of creating another active notification.

## Inspector Behavior

The Notification Rules inspector section reads `CarrierNotificationRule` rows from the carrier detail envelope. Empty rules render `No carrier notification rules`; present rules show rule key, event type, recipient role, routing target, active state, suppression key, last notification state, and audit state.

## Audit Requirements

Audit notification generation through `carrier_notification_rule_update`, `carrier_notification_rule_recipient_resolved`, `carrier_notification_rule_duplicate_suppressed`, `carrier_notification_rule_event_matched`, and `carrier_notification_rule_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, rule key, event type, recipient role, routing target, suppression key, notification state, generated task or communication references, and redaction state without storing credentials, tokens, raw provider payloads, SQL, stack traces, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-notification-rules-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
