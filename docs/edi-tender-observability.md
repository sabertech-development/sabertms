# EDI tender observability

EDI tender observability covers the `/edi` workspace and the company-scoped customer tender API route family.

## Route coverage

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/export`
- `GET /api/loadboard/loads/tenders/partners/health`
- `GET /api/loadboard/loads/tenders/dashboard`
- `POST /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/hold`
- `POST /api/loadboard/loads/tenders/:tender_id/owner`
- `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`
- `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`
- `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`
- `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- planned replay and dead-letter routes

## Structured logs

EDI tender route logs use source `saber_tms`, scope `edi_tenders`, and event name `edi_tenders.route`. Every route log must include route, operation, company, actor, tender id when available, partner id or trading partner when available, control number when available, correlation id, result, success, duration in milliseconds, result count, and redacted filters.

Credentials, tokens, cookies, authorization headers, contact values, raw payload bodies, parsed payload bodies, restricted notes, rates, margins, invoice values, financial values, and partner secrets must be redacted before logging.

## Metrics

| Metric | Purpose |
| --- | --- |
| `edi_tenders_query_latency_ms` | Tender list, detail, payload, partner health, dashboard, and export read latency. |
| `edi_tenders_mutation_failures_total` | Failed intake, accept, reject, hold, owner, review, duplicate, validation, retry, replay, and load-creation mutations. |
| `edi_tenders_deadline_misses_total` | Tenders past response deadline or missed response SLA. |
| `edi_tenders_response_failures_total` | Failed outbound 990 or partner response delivery attempts. |
| `edi_tenders_validation_failures_total` | Inbound tenders that fail parser or business validation. |
| `edi_tenders_duplicate_count` | Duplicate tender or control-number conflicts. |
| `edi_tenders_dead_letter_count` | EDI messages or responses in dead-letter state. |
| `edi_tenders_replay_failures_total` | Failed controlled replay, reprocess, or backfill attempts. |
| `edi_tenders_partner_ack_delay_ms` | Delay between outbound response or inbound message and expected 997/999 acknowledgment. |
| `edi_tenders_export_failures_total` | Failed tender exports or export audit failures. |

## Alert thresholds

| Signal | Metric | Severity | Threshold | Runbook |
| --- | --- | --- | --- | --- |
| `slow_edi_tender_queries` | `edi_tenders_query_latency_ms` | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | `slow-edi-tender-queries` |
| `mutation_failures` | `edi_tenders_mutation_failures_total` | critical | 15 failed tender mutations in 10 minutes or 5xx over 2% for 5 minutes. | `edi-tender-mutation-failures` |
| `deadline_miss_spike` | `edi_tenders_deadline_misses_total` | high | 5 missed deadlines in 15 minutes warns; 15 in 15 minutes is critical. | `edi-tender-deadline-misses` |
| `response_failure_spike` | `edi_tenders_response_failures_total` | critical | 3 response failures in 10 minutes warns; 10 in 10 minutes is critical. | `edi-response-failures` |
| `validation_failure_spike` | `edi_tenders_validation_failures_total` | high | 10 validation failures in 15 minutes warns; 25 in 15 minutes is critical. | `edi-validation-failures` |
| `duplicate_spike` | `edi_tenders_duplicate_count` | medium | 10 duplicate conflicts in 30 minutes warns; 25 in 30 minutes is critical. | `edi-duplicate-spike` |
| `dead_letter_backlog` | `edi_tenders_dead_letter_count` | high | Backlog over 5 for 15 minutes warns; over 20 is critical. | `edi-dead-letter-backlog` |
| `replay_failures` | `edi_tenders_replay_failures_total` | high | 2 replay failures in 30 minutes warns; 5 in 30 minutes is critical. | `edi-replay-failures` |
| `partner_ack_delay` | `edi_tenders_partner_ack_delay_ms` | high | p95 over 15 minutes for 30 minutes warns; p95 over 60 minutes for 15 minutes is critical. | `edi-partner-ack-delay` |
| `export_failures` | `edi_tenders_export_failures_total` | medium | 3 failed exports in 30 minutes warns; 10 failed exports is critical. | `edi-export-failures` |

## Runbook anchors

### slow-edi-tender-queries

Check tender list, detail, payload, partner health, dashboard, and export latency by company, partner, filter breadth, and route. Review database locks, query plans, broad filters, payload volume, and Code Engine CPU or memory pressure.

### edi-tender-mutation-failures

Check auth, permission, CSRF, rate limit, idempotency, tenant scope, partner scope, validation, audit-write, and database errors before retrying unsafe tender mutations.

### edi-tender-deadline-misses

Review response SLA rules, partner-specific deadline settings, business calendar configuration, owner assignment, pricing and capacity blockers, and expired tenders still waiting for action.

### edi-response-failures

Review outbound 990 response delivery, VAN/SFTP/API transport health, partner configuration, credentials, response payload validation, retry state, and acknowledgment status.

### edi-validation-failures

Review parser errors, required segment drift, partner profile changes, unsupported message types, malformed payloads, and recent mapping changes.

### edi-duplicate-spike

Review ISA, GS, ST, BGN, tender id, customer reference, and lane duplicate matching. Confirm duplicates are not caused by replay, partner resend, or idempotency drift.

### edi-dead-letter-backlog

Review dead-letter reason, affected partner, retryability, payload redaction, and whether supervisor approval is required before replay.

### edi-replay-failures

Review replay approval, message count, route scope, partner profile version, idempotency key, and previous replay audit events.

### edi-partner-ack-delay

Review 997/999 acknowledgment expectations, transport health, partner mailbox backlog, outbound response status, and partner-specific acknowledgment rules.

### edi-export-failures

Review export permissions, filters, row cap, CSV generation, audit-write failures, and redaction enforcement.

STLoads remains the loadboard of record. EDI tender observability may reference STLoads-related tender outcomes, but it must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
