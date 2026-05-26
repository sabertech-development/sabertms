# Loads Monitoring Alerts

Loads monitoring alerts cover production health for the operator Loads workspace.

## Route Coverage

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/stloads/events`

## Alert Policy

| Signal | Metric | Owner | Severity | Threshold | Response |
| --- | --- | --- | --- | --- | --- |
| `high_error_rate` | `loads_mutation_failures_total` | backend owner | critical | 15 failed load mutations in 10 minutes or HTTP 5xx rate over 2% for 5 minutes. | Check Code Engine revision logs, database connectivity, migration state, and pause risky bulk actions if failures are mutation-specific. |
| `slow_queries` | `loads_query_latency_ms` | database owner | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | Review load query plans, index usage, database CPU, locks, slow query logs, and broad operator filters. |
| `failed_stloads_push_spike` | `loads_stloads_failures_total` | loadboard owner | high | 3 STLoads failures in 10 minutes warns; 10 failures in 10 minutes is critical. | Check STLoads portal health, integration credentials, local handoff events, and keep Saber-owned load routes available while STLoads recovers. |
| `failed_exports` | `loads_export_rows_total` | ops owner | medium | 3 failed exports in 30 minutes or repeated exports reaching the configured row cap. | Check export audit rows, operator filters, CSV generation, browser download behavior, and ask operators to narrow filters if capped exports repeat. |
| `auth_failures` | `auth_session_failures_total` | security owner | critical | 5 unexpected 401 or 403 responses per route in 10 minutes for authenticated operators. | Check session cookie settings, auth middleware logs, Loads permission drift, and escalate possible credential or permission incidents. |
| `stale_tracking_spike` | `loads_tracking_stale_total` | operations owner | medium | 10 visible stale-tracking loads for 15 minutes warns; 25 for 15 minutes is critical. | Review carrier update cadence, latest tracking events, late pickup/delivery risk, and create operator follow-up tasks when stale tracking remains unresolved. |

## Load Boards alerts

| Signal | Metric | Owner | Severity | Threshold | Response |
| --- | --- | --- | --- | --- | --- |
| `loadboards_stloads_unavailable` | `loadboards_stloads_availability` | loadboard owner | critical | Availability value 0 for 5 minutes on STLoads handoff, webhook, or retry routes. | Check STLoads portal availability, `LOADBOARD_BASE_URL`, runtime credential source, and keep Saber-owned Loads routes available while STLoads recovers. |
| `loadboards_webhook_failures` | `loadboards_webhook_processing_failures_total` | loadboard owner | high | 3 webhook processing failures in 10 minutes warns; 10 in 10 minutes is critical. | Review STLoads webhook event failures, duplicate or stale event volume, webhook route health, and database event writes. |
| `loadboards_push_failures` | `loadboards_mutation_failures_total` | loadboard owner | high | 3 failed push or handoff mutations in 10 minutes warns; 10 in 10 minutes is critical. | Check failed push, withdraw, close, requeue, and bulk handoff audit rows before retrying. |
| `loadboards_queue_backlog` | `loadboards_queued_handoffs_total` | operations owner | medium | 25 queued handoffs for 15 minutes warns; 50 for 15 minutes is critical. | Review queued rows, oldest waiting handoff, STLoads availability, webhook freshness, and customer-impacting freight. |
| `loadboards_stale_handoffs` | `loadboards_stale_handoffs_total` | operations owner | high | 10 stale handoffs for 15 minutes warns; 25 for 15 minutes is critical. | Review stale, drifted, held, or out-of-order rows and run reconciliation before resending state. |
| `loadboards_credential_failures` | `loadboards_stloads_availability` | security owner | critical | Any credential-invalid, credential-expired, or access-denied STLoads failure in 5 minutes. | Validate the STLoads credential source, rotate exposed or invalid credentials, and verify logs/screenshots contain no secret values. |
| `loadboards_repeated_retry_failures` | `loadboards_retries_total` | loadboard owner | high | 10 retries in 15 minutes warns; 25 retries in 15 minutes is critical. | Review retry audit rows, source sync error ids, retryability, and persistent rejection or timeout patterns. |

## Release Gate

Loads release is blocked when monitoring alerts are missing for high error rate, slow queries, failed STLoads push spikes, failed exports, auth failures, stale tracking spikes, STLoads unavailable, webhook failures, Load Boards push failures, queue backlog, stale handoffs, credential failures, or repeated retry failures.

Monitoring setup must name alert owners and severity before production signoff.
