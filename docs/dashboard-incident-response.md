# Dashboard Incident Response

## Scope

This runbook covers dashboard outage, stale data, failed loadboard sync, and database errors for the Saber TMS operator dashboard.

Incident response must preserve tenant isolation, avoid exposing credentials, and prefer safe read-only diagnosis before mutation or rollback actions.

## First Checks

1. Confirm the Code Engine application status for `sabertms`.
2. Confirm the latest revision and image digest.
3. Check `/`, `/login`, `GET /api/auth/session`, and `GET /api/dashboard`.
4. Capture the correlation id from the failing response when present.
5. Confirm whether the incident affects one company, one role, one route family, or all dashboard users.

## Dashboard Outage

Symptoms:

- `/dashboard` does not load.
- `GET /api/dashboard` returns 5xx.
- Code Engine revision is not ready.
- Login succeeds but dashboard data never appears.

Diagnosis:

- Check Code Engine logs for startup errors, panic output, failed migrations, port binding errors, and missing environment variables.
- Check Code Engine events for failed image pull, readiness failure, memory pressure, restart loops, or revision traffic split problems.
- Check `GET /api/auth/session` before dashboard data routes to separate auth failure from dashboard failure.
- Check `GET /api/dashboard/health` with an admin account when available.

Route coverage:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/health`

Immediate actions:

- If the current revision is bad, rollback to the last known good Code Engine revision.
- If the database is unavailable, keep mutation routes disabled by failure state and avoid retry storms.
- If auth is failing, do not bypass session middleware.

## Stale Data

Symptoms:

- Dashboard renders old records.
- Refresh returns warnings.
- Operational Health shows stale provider state.
- Summary counts do not match section rows.

Diagnosis:

- Check `POST /api/dashboard/refresh` response warnings.
- Check `GET /api/dashboard/health` provider timestamps and failure reasons.
- Check dashboard audit events for recent refresh, stream, export, and mutation activity.
- Check database replication, transaction latency, and query duration.

Route coverage:

- `GET /api/dashboard`
- `GET /api/dashboard/health`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/stream`

Immediate actions:

- Prefer targeted provider recovery before application rollback.
- If stale data follows a deploy, rollback the revision and verify refresh behavior.
- If only one company is stale, check company-scoped records before broad remediation.

## Failed Loadboard Sync

Symptoms:

- STLoads push fails.
- Loadboard status is stuck queued or failed.
- Operator sees loadboard sync warning.
- Loadboard handoff route does not open expected portal state.

Diagnosis:

- Check `POST /api/dashboard/actions/push-loadboard` response and dashboard audit event.
- Check loadboard client logs for remote status, timeout, malformed response, retry, and correlation id.
- Check STLoads portal availability.
- Check loadboard source id and push status fields on `GET /api/dashboard/loads`.

Route coverage:

- `GET /api/dashboard/loads`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/push-loadboard`

Immediate actions:

- Do not manually duplicate a loadboard push without checking audit events.
- Confirm whether the failure is remote unavailable, permission denied, validation failure, or local database write failure.
- If retrying, preserve the original load and company scope.

## Database Errors

Symptoms:

- Dashboard routes return 5xx.
- Sections show unavailable state.
- Migrations fail on startup.
- Query latency increases sharply.

Diagnosis:

- Check database metrics for connections, CPU, memory, locks, slow queries, and storage.
- Check Code Engine logs for SQLx errors, migration errors, timeout messages, pool exhaustion, and schema search path problems.
- Check `DATABASE_URL`, `DATABASE_SCHEMA`, and `RUN_MIGRATIONS` configuration in the Code Engine secret or environment group.
- Check query plan notes in `docs/dashboard-query-plans.md` when latency is route-specific.

Route coverage:

- `GET /api/dashboard`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `GET /api/dashboard/export`

Immediate actions:

- If a new migration caused the incident, follow `docs/dashboard-per-phase-rollback.md`.
- If the database is saturated, reduce dashboard retry pressure and investigate high-latency routes.
- If a schema variable is wrong, correct configuration and restart the revision.

## Log Locations

Code Engine logs:

- `ibmcloud ce application logs -f -n sabertms`
- Code Engine application console for revision logs and instance restarts.

Code Engine events:

- `ibmcloud ce application events -n sabertms`
- Code Engine application console events tab.

Application logs:

- Structured backend logs include route, operation, correlation id when present, success flag, duration, and sanitized error context.
- Dashboard audit events record preference changes, layout changes, refresh, stream polling, inspector actions, bulk actions, loadboard pushes, and exports.

Database logs:

- PostgreSQL provider logs or managed database console.
- Slow query logs when enabled.

## Metric Locations

Code Engine metrics:

- IBM Cloud Code Engine application metrics for requests, latency, instance count, restarts, CPU, memory, and readiness.

Database metrics:

- PostgreSQL CPU, memory, storage, connection count, lock waits, transaction rate, slow queries, and replication status.

Loadboard metrics:

- Loadboard route error count, timeout count, remote response status, push success count, push rejection count, and push failure count.

Dashboard route metrics:

- `GET /api/dashboard` latency and error rate.
- Section route latency and error rate.
- `POST /api/dashboard/refresh` warning and failure count.
- `POST /api/dashboard/actions/push-loadboard` success, rejection, timeout, and failure count.
- `GET /api/dashboard/export` duration, timeout, and permission-denied count.

## Escalation

Owner roles:

- Operations owner: confirms dispatcher impact, affected company, and acceptable workaround.
- Backend owner: diagnoses dashboard API, database, migrations, auth, and loadboard integration.
- Frontend owner: diagnoses dashboard rendering, filters, inspector, stale states, and browser-specific issues.
- Database owner: diagnoses PostgreSQL health, locks, query plans, storage, and backup/restore.
- IBM Cloud owner: diagnoses Code Engine revision, image pull, registry, scaling, networking, and secret binding.
- Loadboard owner: diagnoses STLoads portal and loadboard push integration.

Escalation path:

1. Assign incident commander.
2. Assign backend and operations owners for all dashboard incidents.
3. Add database owner for database errors or stale data tied to query/storage health.
4. Add IBM Cloud owner for Code Engine readiness, image pull, scaling, or secret binding.
5. Add loadboard owner for failed loadboard sync.
6. Add frontend owner for route success with broken UI behavior.

## Rollback

Use rollback when the current revision, migration, or configuration change is the likely cause and mitigation is slower than restoring service.

Rollback references:

- `docs/dashboard-per-phase-rollback.md`
- `docs/dashboard-migration-risk-classification.md`
- Code Engine previous revision
- Last known good public-registry image

After rollback:

- Verify `/`, `/login`, `GET /api/auth/session`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, and the affected route family.
- Record the rollback reason, revision, image digest, route evidence, and remaining follow-up tasks.

## Production Gate

Incident notes are complete when:

- dashboard outage diagnosis is documented
- stale data diagnosis is documented
- failed loadboard sync diagnosis is documented
- database errors diagnosis is documented
- log locations are listed
- metric locations are listed
- escalation contacts or owner roles are listed
- rollback references are listed
- affected dashboard routes are named
