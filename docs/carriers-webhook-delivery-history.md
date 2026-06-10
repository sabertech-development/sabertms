# Carrier Webhook Delivery History

## Scope

Track webhook delivery attempts, status, response code, retry count, and failure reason for carrier API subscription deliveries. This delivery history is represented in the frontend by `CarrierWebhookDelivery`, governed by `CarrierWebhookDeliveryPolicy`, surfaced through `carrier_webhook_delivery_rows`, and checked by `scripts/carriers-webhook-delivery-history-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_webhook_delivery_history_store` | Track webhook delivery attempts, status, response code, retry count, and failure reason through `delivery_key`, `attempt_number`, `delivery_status`, `response_code`, `retry_count`, `failure_reason`, `task_id`, `payload_hash`, `payload_redacted`, `suppression_state`, `next_retry_at`, and `audit_state`. | `carrier_webhook_deliveries_query_failed` | `carrier_webhook_delivery_history_read` |
| `carrier_webhook_delivery_task_link` | Link failed deliveries to Tasks through `task_id` when operator follow-up is required. | `carrier_webhook_delivery_task_link_missing` | `carrier_webhook_delivery_task_linked` |
| `carrier_webhook_delivery_payload_redaction` | Redact payloads unless permissioned and show `carrier_webhook_delivery_payload_redacted` or payload hash evidence only. | `carrier_webhook_delivery_payload_forbidden` | `carrier_webhook_delivery_payload_redacted` |
| `carrier_webhook_delivery_retry_control` | Add retry controls for failed, queued, or retrying deliveries that are not suppressed. | `carrier_webhook_delivery_retry_failed` | `carrier_webhook_delivery_retry` |
| `carrier_webhook_delivery_suppression_control` | Add suppression controls requiring a reason while preserving linked Task evidence. | `carrier_webhook_delivery_suppression_failed` | `carrier_webhook_delivery_suppressed` |
| `carrier_webhook_delivery_audit` | Audit delivery reads, task links, retries, suppressions, payload redaction, state changes, and failures. | `carrier_webhook_delivery_audit_failed` | `carrier_webhook_delivery_audit` |

## Task Links

Link failed deliveries to Tasks whenever the carrier webhook failure needs owner follow-up, compliance review, accounting review, dispatcher action, or integration support. Task links must preserve `task_id`, delivery status, response code, retry count, failure reason, and redaction state.

## Payload Redaction

`carrier_webhook_delivery_payload_display` redacts payloads unless permissioned with `carriers.webhooks.payload`. Unpermissioned rows show `carrier_webhook_delivery_payload_redacted`; permissioned rows may show payload hash evidence such as `Payload hash sha256:...` but must not show raw headers, authorization values, bearer tokens, API keys, shared secrets, raw provider payloads, SQL errors, stack traces, or cross-company identifiers.

## Retry And Suppression

Add retry and suppression controls for failed delivery follow-up.

`carrier_webhook_delivery_retry_eligible` allows retry only for failed, queued, or retrying delivery status when the delivery is not suppressed or permanently suppressed. Suppression controls require a reason and preserve failed delivery evidence without creating duplicate retry work.

## Inspector Behavior

The Webhook Deliveries inspector section reads `CarrierWebhookDelivery` rows from the carrier detail envelope. Empty histories render `No carrier webhook deliveries`; present rows show attempt number, status, response code, retry count, failure reason, linked Task, payload redaction state, suppression state, next retry time, retry eligibility, and audit state.

## Audit Requirements

Audit delivery changes through `carrier_webhook_delivery_history_read`, `carrier_webhook_delivery_task_linked`, `carrier_webhook_delivery_payload_redacted`, `carrier_webhook_delivery_retry`, `carrier_webhook_delivery_suppressed`, and `carrier_webhook_delivery_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, delivery key, attempt number, status, response code, retry count, failure reason, task id, payload hash, payload redaction state, suppression state, next retry, action reason, changed fields, and stable errors without storing credentials, tokens, raw payloads, SQL, stack traces, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-webhook-delivery-history-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
