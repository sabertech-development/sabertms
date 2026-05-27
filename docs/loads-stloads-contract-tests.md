# Loads STLoads Contract Tests

Loads STLoads contract tests verify the payloads exchanged between Saber TMS and STLoads without requiring a live external mutation during local verification.

## Route Coverage

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/loads/:id/stloads`
- `GET /api/loadboard/loads/reconciliation/failures`

## Saber Push Payload

The Saber push payload is the outbound contract for a load handoff to STLoads. Required fields:

- `source`
- `contract_version`
- `load_id`
- `load_number`
- `company_name`
- `customer`
- `origin`
- `destination`
- `pickup_at`
- `delivery_at`
- `equipment`
- `references`
- `callback_route`

The payload source must be `saber_tms`. The callback route must be `POST /api/loadboard/stloads/webhooks/status`. References must be trimmed, empty values removed, and capped before handoff.

## Saber-to-STLoads Action Payloads

Saber-to-STLoads action contract tests verify the local action payloads created before external processing. The push payload and queue payload return `contract_version`, `load_id`, `status`, and `route`, and both record local handoff audit facts with `push_status=queued` and `loadboard_source_id=stloads`.

The withdraw payload, close payload, and requeue payload return `contract_version`, `load_id`, `action`, `status`, `message`, and `route`. Their recorded event types must remain stable:

- `stloads_withdraw_queued`
- `stloads_close_queued`
- `stloads_requeue_requested`

These action payloads must be accepted local commands only. They must not expose STLoads credentials, raw provider responses, SQL errors, stack traces, or browser-only state.

## STLoads Response Payload

The STLoads response payload is the normalized remote response contract. Required fields:

- `accepted`
- `remote_load_id`
- `status`
- `message`
- `retryable`

Remote status values are normalized through the same status map used by webhook reconciliation. `remote_load_id` and `message` are trimmed before persistence or audit.

## Webhook Payload

The webhook payload is the inbound status contract from STLoads. Required fields:

- `event_id`
- `load_id`
- `remote_load_id`
- `status`
- `occurred_at`
- `sequence`
- `reason`

Webhook handling must normalize remote statuses, dedupe by `event_id`, reject out-of-order `sequence` or `occurred_at` values as stale, redact secret-bearing reasons, and preserve company scope through the matched load record.

## STLoads Webhook Event Payloads

STLoads webhook event contract tests cover booked, cancelled, closed, message, status update, rate response, and document update payloads. Each accepted event must keep these fields stable:

- `contract_version`
- `load_id`
- `event_id`
- `status`
- `decision`
- `normalized_status`
- `stloads_state`
- `notification_kind`

Booked events normalize to `covered`, cancelled events normalize to `cancelled`, closed events normalize to `closed`, message events normalize to `carrier_message`, status update events normalize to `status_update`, rate response events normalize to `rate_response`, and document update events normalize to `document_update`.

Webhook event payloads must preserve operator-safe labels, trim remote record ids, record `source=stloads`, and avoid exposing credentials, raw provider errors, SQL errors, stack traces, or private financial detail to unpermitted users.

## Failure Response Handling

The failure response handling contract covers provider errors and local rejection paths.

Failure response handling must return a stable machine code, retryable flag, and route name for the STLoads push path. Retryable failures include provider unavailability, timeout, rate limit, and transient upstream errors. Non-retryable failures include validation rejection, missing permission, missing load, and invalid payload.

Failures must not duplicate external side effects. Local audit evidence must remain available through load events and search audit rows.

## Production Gate

Before production signoff:

- Saber push payload tests must pass.
- Saber-to-STLoads action payload tests must pass.
- STLoads response payload tests must pass.
- Webhook payload tests must pass.
- STLoads webhook event payload tests must pass.
- Failure response handling tests must pass.
- `apiroutes.md` must name every affected route.
- No test may require live STLoads mutation unless explicitly marked as an integration smoke test.
