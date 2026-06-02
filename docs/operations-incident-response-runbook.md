# Operations Incident Response Runbook

This runbook covers production incidents for the Saber TMS Operations section. It is used when operators report broken work queues, failed actions, stale data, authentication failures, provider outages, or unsafe results in the Operations command center.

## Required Dashboards And Routes

Use these UI routes first:

- `/operations` for the command center and cross-module queue.
- `/dashboard` for high-level company health.
- `/loads` for load impact and operational state.
- `/load-boards` for STLoads publishing and webhook state.
- `/tracking` for tracking freshness, provider health, and location exceptions.
- `/edi` for tender intake, response state, and failed acknowledgements.
- `/documents` for document uploads, required packets, and failed processing.
- `/tasks` for owner work and follow-up actions.

Use these API routes during diagnosis:

- `GET /api/operations/command-center`
- `GET /api/operations/observability`
- `GET /api/operations/audit`
- `GET /api/operations/activity`
- `GET /api/operations/retention-policy`
- `POST /api/operations/legal-holds`
- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

## Incident Command Rules

- Assign one incident commander before making production changes.
- Preserve evidence before mutation: timestamps, route, actor, company, correlation ID, request ID, response code, and affected record IDs.
- Do not expose credentials, private notes, precise coordinates, contact details, margin, cost data, audit payloads, or stack traces in operator or customer messages.
- Use `GET /api/operations/retention-policy` before purging or archiving operational records.
- Use `POST /api/operations/legal-holds` before disputed deletion, customer claim, litigation, regulatory inquiry, or audit preservation work.
- Pause unsafe provider-backed actions during provider incidents while keeping safe reads and manual review available.

## Diagnosis

### Code Engine

- Check the active Code Engine application revision, image tag, environment variables, secret bindings, startup logs, and health route.
- Compare the active revision to the last known working revision.
- Confirm the app is using the expected public registry image reference and that startup completed without migration, asset, or auth errors.
- Inspect `GET /api/operations/observability` for route latency, failed actions, provider outage signals, queue depth, and stale record counts.

### Database

- Confirm `DATABASE_URL`, migration state, connection pool availability, schema search path, and recent migration IDs.
- Do not run destructive rollback steps without a database owner and incident commander approval.
- Prefer forward correction migrations when production data may have been written under the new schema.
- Check `GET /api/operations/audit` and `GET /api/operations/activity` for missing or duplicated mutations.

### STLoads

- Check `/load-boards` and `POST /api/loadboard/stloads/push?load_id={load_id}` behavior for affected loads.
- Confirm STLoads credentials, target portal availability, webhook acknowledgements, retry queue depth, and failed event counts.
- Keep loadboard publishing disabled only for provider-dependent actions; leave queue review and manual load work visible.

### EDI

- Check `/edi`, `GET /api/loadboard/loads/tenders`, tender response status, acknowledgement state, and failed response issues.
- Preserve raw tender identifiers and correlation IDs without showing private payload bodies in operator status messages.
- Confirm accept, reject, review, and response-issue buttons are wired to the current route contract.

### Tracking

- Check `/tracking`, stale update counts, provider uptime, carrier response state, and tracking exceptions in `GET /api/operations/command-center`.
- Avoid exposing precise coordinates or private contact details unless the current user is explicitly permitted.
- During provider outages, keep manual check-call and exception workflows available while pausing unsafe GPS refreshes.

### Document

- Check `/documents`, required packet state, upload status, template generation, virus scan state, and document processing errors.
- Preserve BOL, POD, rate confirmation, and invoice packet evidence for downstream billing and customer claims.
- Do not expose restricted document metadata or private notes in customer-safe status language.

### Auth

- Check `GET /api/auth/session`, login state, cookie/session expiration, company scope, role permissions, and route-level `403` responses.
- Confirm the affected user has the required route permission instead of broadening access during an incident.
- Treat repeated auth failures as a security incident until ruled out.

## Owner Escalation

| Area | Primary Owner | Escalate When |
| --- | --- | --- |
| Incident command | Operations incident commander | Multiple modules affected or customer-visible impact exists |
| Code Engine | DevOps owner | Revision, image, environment, secret, or startup failure is suspected |
| Database | Database owner | Migration, pool, schema, corruption, or data-loss risk exists |
| STLoads | Loadboard owner | Publish, webhook, credential, or portal reachability fails |
| EDI | EDI owner | Tender intake, accept/reject, or acknowledgement fails |
| Tracking | Tracking owner | Provider outage, stale updates, or check-call failure affects loads |
| Document | Document owner | Upload, required packet, template, scan, or storage failure occurs |
| Auth/security | Security owner | Login, session, permission, suspicious access, or credential issue occurs |
| Customer communication | Business owner | Customer-facing delay, inaccurate status, or outage notice is needed |

## Rollback

- For UI or route regressions, roll back Code Engine to the previous known-good revision or image after the incident commander confirms the impact.
- For database-related regressions, do not run destructive rollback automatically. Stop unsafe writes, preserve evidence, and coordinate a forward fix or restore plan with the database owner.
- For provider outages, do not roll back application code unless the app introduced the provider failure. Degrade unsafe actions and keep safe work visible.
- After rollback, rerun the smoke tests below and record the evidence in the incident record template.

## Smoke Tests

Run these checks before closing the incident:

- Sign in and confirm `GET /api/auth/session` returns the expected company and permissions.
- Open `/operations` and confirm `GET /api/operations/command-center` returns rows or a clean empty state.
- Open `/dashboard`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, and `/document-templates`.
- Confirm no raw stack trace, SQL error, provider secret, credential, private note, precise coordinate, margin, or cost data appears in the UI.
- Confirm blocked actions show plain English next steps.
- Confirm safe actions still work during provider-specific degradation.
- Confirm `GET /api/operations/observability` reports the affected route, metric, alert, or degradation state.
- Confirm `GET /api/operations/audit` and `GET /api/operations/activity` preserve mutation evidence where a write occurred.
- Confirm legal hold behavior with `GET /api/operations/retention-policy` and `POST /api/operations/legal-holds` when evidence preservation is required.

## Customer-Safe Status Language

Use concise language that explains business impact without leaking implementation details.

- "We are investigating a delay in Operations updates. Your freight records remain protected. Next update: {time}."
- "Loadboard publishing is temporarily paused while we verify provider connectivity. Dispatch work remains visible internally. Next update: {time}."
- "Tracking updates are delayed for some shipments. We are keeping manual follow-up available. Next update: {time}."
- "Document processing is delayed. Uploaded files are preserved while the team verifies processing status. Next update: {time}."

Never include stack traces, database names, credentials, tokens, secret names, private notes, precise coordinates, internal cost or margin data, raw EDI payloads, or audit payloads in customer-safe status language.

## Incident Record Template

- Incident ID:
- Started at:
- Closed at:
- Incident commander:
- Business owner:
- Technical owners:
- Affected company:
- Affected modules:
- Affected routes:
- Customer impact:
- Internal impact:
- Correlation IDs:
- Root cause:
- Mitigation:
- Rollback action:
- Smoke tests completed:
- Legal hold applied:
- Customer-safe status language used:
- Follow-up work:
