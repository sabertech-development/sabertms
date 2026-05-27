# EDI tender monitoring alerts

EDI tender monitoring alerts use the metrics and runbook anchors defined in `docs/edi-tender-observability.md`.

## Alert Policies

| Signal | Metric | Owner | Severity | Threshold | Response |
| --- | --- | --- | --- | --- | --- |
| `high_error_rate` | `edi_tenders_mutation_failures_total` | backend owner | critical | 15 failed tender mutations in 10 minutes or route 5xx over 2% for 5 minutes. | Check Code Engine logs, auth, permission, CSRF, idempotency, rate limits, audit writes, and database errors. Pause unsafe tender mutations until cause is known. |
| `slow_tender_queries` | `edi_tenders_query_latency_ms` | database owner | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | Review tender list, detail, payload, partner health, dashboard, and export latency. Check filters, payload size, query plans, locks, and Code Engine pressure. |
| `inbound_failure_spike` | `edi_tenders_validation_failures_total` | edi owner | high | 10 validation failures in 15 minutes warns; 25 in 15 minutes is critical. | Review inbound 204 parser errors, malformed segments, partner profile drift, and mapping changes. |
| `response_failure_spike` | `edi_tenders_response_failures_total` | integration owner | critical | 3 response failures in 10 minutes warns; 10 in 10 minutes is critical. | Check outbound 990 delivery, transport credentials, partner endpoint health, retry idempotency, and audit evidence. |
| `deadline_miss_spike` | `edi_tenders_deadline_misses_total` | operations owner | high | 5 missed deadlines in 15 minutes warns; 15 in 15 minutes is critical. | Review pending queues, owners, pricing blockers, capacity blockers, customer-critical tenders, and response SLA rules. |
| `duplicate_spike` | `edi_tenders_duplicate_count` | edi owner | medium | 10 duplicate conflicts in 30 minutes warns; 25 in 30 minutes is critical. | Review control numbers, tender ids, references, partner resend behavior, replay drift, and idempotency mismatch. |
| `dead_letter_backlog` | `edi_tenders_dead_letter_count` | integration owner | high | Backlog over 5 for 15 minutes warns; over 20 is critical. | Review dead-letter reasons, affected partner, retryability, redaction, and supervisor approval before replay. |
| `partner_ack_delay` | `edi_tenders_partner_ack_delay_ms` | integration owner | high | p95 over 15 minutes for 30 minutes warns; p95 over 60 minutes for 15 minutes is critical. | Review expected 997/999 acknowledgments, transport health, mailbox backlog, and affected tender records. |
| `failed_exports` | `edi_tenders_export_failures_total` | ops owner | medium | 3 failed exports in 30 minutes warns; 10 failed exports is critical. | Check export permissions, filters, row cap, CSV generation, audit-write failures, and redaction exclusions. |
| `replay_failures` | `edi_tenders_replay_failures_total` | backend owner | high | 2 replay failures in 30 minutes warns; 5 in 30 minutes is critical. | Verify replay approval, idempotency, message count, partner profile version, mapping state, and duplicate prevention. |

## Route Coverage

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

Production release is blocked when any required EDI tender alert lacks owner, severity, threshold, response step, route coverage, or runbook anchor.

STLoads remains the loadboard of record. EDI tender alerts report Saber TMS tender workflow health and must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
