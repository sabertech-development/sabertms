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
- `POST /api/loadboard/stloads/webhooks/status`

## Alert Policy

| Signal | Metric | Owner | Severity | Threshold | Response |
| --- | --- | --- | --- | --- | --- |
| `high_error_rate` | `loads_mutation_failures_total` | backend owner | critical | 15 failed load mutations in 10 minutes or HTTP 5xx rate over 2% for 5 minutes. | Check Code Engine revision logs, database connectivity, migration state, and pause risky bulk actions if failures are mutation-specific. |
| `slow_queries` | `loads_query_latency_ms` | database owner | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | Review load query plans, index usage, database CPU, locks, slow query logs, and broad operator filters. |
| `failed_stloads_push_spike` | `loads_stloads_failures_total` | loadboard owner | high | 3 STLoads failures in 10 minutes warns; 10 failures in 10 minutes is critical. | Check STLoads portal health, integration credentials, local handoff events, and keep Saber-owned load routes available while STLoads recovers. |
| `failed_exports` | `loads_export_rows_total` | ops owner | medium | 3 failed exports in 30 minutes or repeated exports reaching the configured row cap. | Check export audit rows, operator filters, CSV generation, browser download behavior, and ask operators to narrow filters if capped exports repeat. |
| `auth_failures` | `auth_session_failures_total` | security owner | critical | 5 unexpected 401 or 403 responses per route in 10 minutes for authenticated operators. | Check session cookie settings, auth middleware logs, Loads permission drift, and escalate possible credential or permission incidents. |
| `stale_tracking_spike` | `loads_tracking_stale_total` | operations owner | medium | 10 visible stale-tracking loads for 15 minutes warns; 25 for 15 minutes is critical. | Review carrier update cadence, latest tracking events, late pickup/delivery risk, and create operator follow-up tasks when stale tracking remains unresolved. |

## Release Gate

Loads release is blocked when monitoring alerts are missing for high error rate, slow queries, failed STLoads push spikes, failed exports, auth failures, or stale tracking spikes.

Monitoring setup must name alert owners and severity before production signoff.
