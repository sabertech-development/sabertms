# Load Boards Webhook Security Controls

Document: `docs/loadboards-webhook-security.md`

Load Boards webhook security controls protect inbound STLoads webhook processing before Saber TMS trusts, persists, or applies provider events. Backend contract `load_board_webhook_security_controls(` owns the control labels, enforcement points, stable failure codes, and audit events.

This adds no backend route. The controls apply to the existing inbound STLoads webhook route and the existing read-only webhook event route.

Verify webhook source, signature or trusted credential, provider event identity, company mapping, replay protection, and idempotency before applying changes. Deduplicate inbound events and preserve ignored, rejected, failed, and applied event evidence.

## Route Surface

- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/stloads/errors/:id/retry`

## Controls

| Control | Enforcement point | Failure code |
| --- | --- | --- |
| signature verification | before payload trust | `stloads_webhook_signature_invalid` |
| timestamp tolerance | before replay check | `stloads_webhook_timestamp_out_of_tolerance` |
| replay protection | before event persistence | `stloads_webhook_replay_blocked` |
| payload size limits | before payload parse | `stloads_webhook_payload_too_large` |
| event id deduplication | before state mutation | `stloads_webhook_event_duplicate` |
| malformed payload rejection | before event persistence | `stloads_webhook_payload_malformed` |

Audit events are `stloads_webhook_security_checked`, `stloads_webhook_security_blocked`, `stloads_webhook_security_duplicate_ignored`, `stloads_webhook_validated`, `stloads_webhook_duplicate_ignored`, `stloads_webhook_rejected`, `stloads_webhook_failed`, and `stloads_webhook_applied`.

Webhook processing must reject invalid signatures, timestamps outside tolerance, replayed requests, oversized payloads, duplicate event ids, and malformed payloads before local load state is changed. Duplicate events may be recorded as ignored evidence, but must not update Saber-owned state twice.

Test coverage must include valid webhook, invalid source, replay, duplicate event, bad company mapping, retry handling, redaction, and audit logging. Retry handling through `POST /api/loadboard/stloads/errors/:id/retry` must reuse the same idempotency checks and must not apply the same provider event twice.

STLoads remains the load board of record. Saber TMS owns local webhook security gates, route documentation, and redacted audit evidence.
