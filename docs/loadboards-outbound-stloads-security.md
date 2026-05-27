# Load Boards Outbound STLoads Security Controls

Document: `docs/loadboards-outbound-stloads-security.md`

Load Boards outbound STLoads security controls protect every server-side request from Saber TMS to STLoads. Backend contract `load_board_outbound_stloads_security_controls(` owns the control labels, enforcement points, stable failure codes, and audit events.

This adds no backend route. The controls apply to existing outbound STLoads mutation and retry routes before any provider request is built, sent, read, audited, or logged.

## Route Surface

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`

## Controls

| Control | Enforcement point | Failure code |
| --- | --- | --- |
| allowlisted base URL | before request build | `stloads_base_url_not_allowed` |
| SSRF protection | before DNS or socket use | `stloads_ssrf_blocked` |
| request timeout | during outbound request | `stloads_request_timeout` |
| payload size limits | before request send | `stloads_payload_too_large` |
| response size limits | while reading provider response | `stloads_response_too_large` |
| redacted logging | before audit or log write | `stloads_log_redaction_required` |

Audit events are `stloads_outbound_security_checked`, `stloads_outbound_security_blocked`, and `stloads_outbound_log_redacted`.

Outbound calls must reject unapproved hosts, private network targets, loopback targets, link-local targets, oversized payloads, oversized responses, missing timeouts, and unredacted logs before creating provider side effects. Logs and audits must redact credentials, tokens, cookies, authorization headers, raw provider secrets, and private request metadata.

STLoads remains the load board of record. Saber TMS owns local security gates, route documentation, and redacted audit evidence.
