# Loads STLoads Contract Tests

Loads STLoads contract tests verify the payloads exchanged between Saber TMS and STLoads without requiring a live external mutation during local verification.

## Route Coverage

- `POST /api/loadboard/stloads/push?load_id={load_id}`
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

## Failure Response Handling

The failure response handling contract covers provider errors and local rejection paths.

Failure response handling must return a stable machine code, retryable flag, and route name for the STLoads push path. Retryable failures include provider unavailability, timeout, rate limit, and transient upstream errors. Non-retryable failures include validation rejection, missing permission, missing load, and invalid payload.

Failures must not duplicate external side effects. Local audit evidence must remain available through load events and search audit rows.

## Production Gate

Before production signoff:

- Saber push payload tests must pass.
- STLoads response payload tests must pass.
- Webhook payload tests must pass.
- Failure response handling tests must pass.
- `apiroutes.md` must name every affected route.
- No test may require live STLoads mutation unless explicitly marked as an integration smoke test.
