# Tracking Observability

Tracking emits structured route logs with `tracking.route` and metric samples under `saber_tms.tracking.metrics`.

Required log fields:

- `route`
- `operation`
- `company`
- `actor_user_id`
- `load_id`
- `tracking_event_id`
- `correlation_id`
- `result`
- `duration_ms`

Metrics:

- `tracking_query_latency_ms`
- `tracking_mutation_failures_total`
- `tracking_stale_total`
- `tracking_no_gps_total`
- `tracking_late_risk_total`
- `tracking_check_call_due_total`
- `tracking_customer_escalations_total`
- `tracking_gps_retry_failures_total`
- `tracking_export_failures_total`

## slow-tracking-queries

Check query plans, broad filters, locks, Code Engine CPU and memory, and database connection pressure. Confirm list, detail, dashboard, event, and export routes remain company-scoped.

## tracking-mutation-failures

Check CSRF, auth, permission, idempotency, concurrency, audit write, and database errors before retrying operator actions.

## stale-tracking-spike

Review loads with stale, missing, or gap tracking status. Prioritize active loads near pickup or delivery.

## no-gps-spike

Check GPS provider health, carrier update availability, and whether the issue is carrier-specific or system-wide.

## late-risk-spike

Review ETA drift, delayed locations, missed appointment windows, and customer escalation needs.

## check-call-due-spike

Prioritize due check calls by appointment time, customer priority, and stale tracking age.

## customer-escalation-spike

Review failed customer updates, delayed carrier responses, and loads needing customer-facing status.

## gps-retry-failures

Check GPS refresh, GPS retry, integration retry, provider credentials, rate limits, and provider outage status.

## tracking-export-failures

Check export permissions, filter size, row caps, CSV generation, and audit write failures.

Routes covered:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking/dashboard`
