# Tracking Monitoring Alerts

Tracking alerts block production release when any required policy lacks an owner, severity, threshold, response steps, or route coverage.

## high_error_rate

- Metric: `tracking_mutation_failures_total`
- Owner: backend owner
- Severity: critical
- Routes: tracking write routes, including `POST /api/loadboard/loads/:id/tracking/events`, check calls, ETA, location, milestones, exceptions, and exception resolution.
- Response steps: check Code Engine logs by company and correlation ID; verify auth, CSRF, permissions, idempotency, concurrency, audit writes, and database health; pause unsafe retry actions until the cause is known.

## slow_tracking_queries

- Metric: `tracking_query_latency_ms`
- Owner: database owner
- Severity: high
- Routes: `GET /api/loadboard/loads/tracking`, tracking detail, tracking events, tracking dashboard, and tracking export.
- Response steps: review list/detail/event/dashboard/export latency; inspect broad filters, stale indexes, query plans, locks, and resource pressure; verify pagination and export caps.

## gps_provider_failure

- Metric: `tracking_gps_retry_failures_total`
- Owner: integration owner
- Severity: high
- Routes: `POST /api/loadboard/loads/:id/tracking/gps/refresh`, `POST /api/loadboard/loads/:id/tracking/gps/retry`, and integration failure retry.
- Response steps: check GPS credentials, rate limits, provider outage status, and whether failures are carrier-specific or system-wide.

## stloads_visibility_failure

- Metric: `tracking_stale_total`
- Owner: integration owner
- Severity: high
- Routes: tracking list, tracking dashboard, and `POST /api/loadboard/stloads/push?load_id={load_id}`.
- Response steps: compare Saber tracking with STLoads visibility, webhook delivery, and failed handoff events; reconcile affected loads before customer-facing updates.

## stale_tracking_spike

- Metric: `tracking_stale_total`
- Owner: operations owner
- Severity: high
- Routes: `GET /api/loadboard/loads/tracking`, check calls, and carrier update requests.
- Response steps: review active stale loads, prioritize pickup and delivery windows, and assign check calls or carrier update requests.

## late_risk_spike

- Metric: `tracking_late_risk_total`
- Owner: operations owner
- Severity: high
- Routes: tracking list, ETA updates, and exception creation.
- Response steps: review ETA drift, delayed locations, appointment windows, and customer-critical loads; create ETA, exception, or customer update actions with audit evidence.

## customer_escalation_spike

- Metric: `tracking_customer_escalations_total`
- Owner: customer success owner
- Severity: high
- Routes: tracking list and customer update routes.
- Response steps: review customer escalation loads, confirm message content and recipient, and escalate operations blockers when carrier data is unavailable.

## failed_customer_updates

- Metric: `tracking_customer_escalations_total`
- Owner: customer success owner
- Severity: high
- Routes: customer updates and integration failure retry routes.
- Response steps: check delivery failures, recipients, templates, permissions, content validation, and customer endpoint status.

## failed_exports

- Metric: `tracking_export_failures_total`
- Owner: operations owner
- Severity: medium
- Routes: `GET /api/loadboard/loads/tracking/export`.
- Response steps: check export permissions, filter size, selected ids, row caps, CSV generation, audit writes, and restricted-field exclusion.
