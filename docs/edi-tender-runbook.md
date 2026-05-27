# EDI tender runbook

This runbook covers production incidents for the Saber TMS EDI / Tenders workspace and the `/api/loadboard/loads/tenders` route family.

## Scope

- Browser route: `/edi`
- Tender list, detail, event, payload, partner health, dashboard, export, intake, decision, review, retry, replay, and dead-letter workflows.
- Monitoring docs: `docs/edi-tender-observability.md` and `docs/edi-tender-monitoring-alerts.md`.

STLoads remains the loadboard of record. Runbook actions may triage local Saber TMS tender workflow state, but must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes.

## First Response

1. Identify affected company, trading partner, tender id, route, operation, correlation id, and time window.
2. Check Code Engine application health, recent revision, instance restarts, CPU, memory, and request latency.
3. Check database connectivity, migration state, locks, slow queries, and storage pressure.
4. Check `saber_tms.edi_tenders` structured logs and `saber_tms.edi_tenders.metrics` metric samples.
5. Confirm no credentials, tokens, raw payload bodies, contact values, rates, margins, or financial values are copied into tickets or incident notes.

## Incidents

### Auth Failure

Signals:

- Operators are redirected to sign-in.
- API routes return `401`, `403`, `loads_csrf_required`, permission errors, or partner-scope errors.
- Alerts: `high_error_rate`.

Recovery:

1. Verify `GET /api/auth/session` returns the expected user, company, and permissions.
2. Check cookie security, session secret, Code Engine environment variables, and recent auth changes.
3. Confirm the operator has required tender permissions and `edi.partner:{trading_partner}` when partner scoped.
4. Retry only safe read routes until auth and permissions are confirmed.

### Partner Outage

Signals:

- Partner health routes show unavailable, delayed acknowledgments, failed responses, or transport backlog.
- Alerts: `response_failure_spike`, `partner_ack_delay`.

Recovery:

1. Check `GET /api/loadboard/loads/tenders/partners/health` and affected tender events.
2. Verify VAN, SFTP, AS2, API, webhook, or mailbox health outside Saber TMS without exposing credentials.
3. Separate partner outage from local credential, validation, or mapping failures.
4. Hold affected tenders or assign owners when deadlines are at risk.

### Inbound Parsing Failure

Signals:

- Inbound 204 tenders fail validation.
- Parsed payload route shows validation or mapping failures.
- Alerts: `inbound_failure_spike`, `validation_failure_spike`.

Recovery:

1. Review validation errors, partner profile version, mapping version, malformed segments, and unsupported message types.
2. Compare against sanitized fixture examples, not production raw payload copied into tickets.
3. Route unsafe payloads to validation or dead-letter workflows.
4. Do not accept, reject, or create loads from invalid tenders until validation is resolved.

### Outbound Response Failure

Signals:

- Accept or reject succeeds locally but outbound 990 response fails or waits for retry.
- Alerts: `response_failure_spike`, `partner_ack_delay`.

Recovery:

1. Check tender event history and response retry state.
2. Verify response payload validation, partner endpoint, transport credentials, and retry idempotency.
3. Retry through `POST /api/loadboard/loads/tenders/:tender_id/retry-response` only when the failure is retryable.
4. Confirm audit evidence is written before marking recovery complete.

### Deadline Miss

Signals:

- Tenders expire or miss response SLA.
- Alerts: `deadline_miss_spike`.

Recovery:

1. Filter `/edi` to expiring and expired tenders.
2. Review owner assignment, pricing blockers, capacity blockers, partner outage, and customer-critical flags.
3. Assign owners or hold tenders with reason when immediate decision is unsafe.
4. Confirm expired tenders are not silently accepted or rejected without audit evidence.

### Dead-Letter Backlog

Signals:

- Dead-letter count rises or replay queue stalls.
- Alerts: `dead_letter_backlog`.

Recovery:

1. Group dead-letter records by company, partner, message type, reason, and retryability.
2. Separate malformed payloads from transport, credential, mapping, and timeout failures.
3. Require supervisor or admin approval before production replay.
4. Record skipped, replayed, failed, and resolved counts.

### Replay Failure

Signals:

- Replay, reprocess, or backfill fails repeatedly.
- Alerts: `replay_failures`.

Recovery:

1. Verify replay approval, idempotency key, message count, partner profile version, and time range.
2. Stop repeated replay attempts until the failing mapping, payload, or transport issue is identified.
3. Confirm replay does not create duplicate loads or duplicate partner responses.
4. Record correlation id and audit event before closing incident.

### Export Failure

Signals:

- `GET /api/loadboard/loads/tenders/export` fails or export audit write fails.
- Alerts: `failed_exports`.

Recovery:

1. Check export permission, filters, row cap, CSV generation, and audit-write failures.
2. Confirm restricted payload, contact, rate, margin, and financial fields are excluded.
3. Ask operators to narrow filters when exports repeatedly hit caps.
4. Rerun export only after audit evidence is healthy.

### Database Issue

Signals:

- Tender list, detail, export, event, or mutation routes fail with database errors.
- Alerts: `high_error_rate`, `slow_tender_queries`.

Recovery:

1. Check database connectivity, connection pool saturation, locks, CPU, memory, slow queries, and recent migrations.
2. Check query plans for list, export, partner health, and event routes.
3. Pause unsafe tender mutations if write health is degraded.
4. Keep read-only status updates to operators terse and factual.

## Rollback

1. Identify last known good Git commit, Docker image, and Code Engine revision.
2. Confirm whether the incident is code, config, database, partner, transport, or data-specific.
3. Do not roll back across incompatible migrations without a reviewed migration plan.
4. Prefer Code Engine revision rollback for code-only regressions.
5. Preserve audit, tender event, and payload-retention evidence before any rollback.
6. After rollback, run smoke checks and confirm alert recovery before closing the incident.

## Smoke Tests

Use environment-provided credentials or secret manager values only. Do not store credentials in repo or paste them into logs.

```powershell
cargo test -p broker-backend --bin broker-backend edi_tender_observability_records_structured_logs_metrics_thresholds_and_runbook
cargo test -p broker-backend --bin broker-backend edi_tender_monitoring_alerts_have_owners_routes_severity_and_response_steps
cargo test -p broker-backend --bin broker-backend edi_tender_runbook_documents_incidents_rollback_smoke_and_routes
```

Manual smoke checks:

- Open `/edi` as an authenticated operator.
- Verify `GET /api/loadboard/loads/tenders` returns only company-scoped and partner-scoped tenders.
- Verify unauthenticated tender API calls fail.
- Verify export remains permission-gated and redacted.
- Verify accept, reject, hold, owner, pricing review, capacity review, duplicate resolution, validation resolution, and retry-response actions remain permission-gated, CSRF-protected, idempotent where retryable, and audited.

## Release Blockers

- Missing owner, severity, threshold, route coverage, or response steps for alerts.
- Missing runbook evidence in `apiroutes.md`.
- Broken auth, company scope, partner scope, permission, CSRF, idempotency, rate-limit, audit, redaction, or smoke checks.
- Demo tenders, fake payloads, placeholder partner records, fake metrics, or unrestricted raw payload exposure.
- Any EDI tender runbook action that mutates STLoads board state outside explicit STLoads handoff routes.
