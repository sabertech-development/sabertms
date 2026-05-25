# Loads Disaster Recovery Validation

Loads disaster recovery validation verifies Saber TMS load workflow behavior after a database restore, Code Engine rollback, or recovery drill.

## Recovery Record

Record these values before validation starts:

- Database backup identifier.
- Restore point timestamp.
- Validation environment.
- Source database and target database.
- Last known good Code Engine revision.
- Last known good registry image digest.
- STLoads portal URL and environment.
- Recovery owner.
- Production signoff owner.

## Database Restore Validation

After restoring the database backup in a validation environment:

- Verify load list through `GET /api/loadboard/loads`.
- Verify archived load access through `GET /api/loadboard/loads/archived`.
- Verify load detail through `GET /api/loadboard/loads/:id`.
- Verify events through `GET /api/loadboard/loads/:id/events`.
- Verify documents through `GET /api/loadboard/loads/:id/documents`.
- Verify accounting through `GET /api/loadboard/loads/:id/accounting`.
- Verify tracking through `GET /api/loadboard/loads/:id/tracking`.
- Verify STLoads state through `GET /api/loadboard/loads/:id/stloads`.
- Verify search handoff through `GET /api/loadboard/search`.
- Verify export controls through `GET /api/loadboard/loads/export`.

Validation must use real company-scoped records from the restored database. Do not use demo records, placeholder records, or cross-company fixtures.

## STLoads State Validation

STLoads is the load board of record for published marketplace state. After restore:

- Compare Saber load board state against `GET /api/loadboard/loads/:id/stloads`.
- Verify reconciliation failures through `GET /api/loadboard/loads/reconciliation/failures`.
- Verify a non-mutating STLoads search path through `GET /api/loadboard/search`.
- Verify the push route contract for `POST /api/loadboard/stloads/push?load_id={load_id}` without pushing from the validation environment unless the recovery owner approves the mutation.
- Record any STLoads state gap between restored Saber data and current STLoads marketplace data.

## Code Engine Rollback Validation

After Code Engine rollback:

- Verify the active `sabertms` revision matches the recorded last known good Code Engine revision.
- Verify the active image digest matches the recorded last known good registry image digest.
- Verify `/`, `/login`, and `/loads` render without stack traces.
- Verify `GET /api/auth/session` returns the expected authenticated or unauthenticated contract.
- Verify `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, and `GET /api/loadboard/loads/export` return safe responses.
- Verify rollback does not expose demo data, placeholders, credentials, tokens, stack traces, or cross-company load data.

## Recovery Gaps

Document recovery gaps before production signoff:

- Missing load rows inside the restore gap.
- Missing events or audit rows inside the restore gap.
- Missing documents or attachment metadata.
- Missing accounting readiness or invoice state.
- Missing tracking events.
- STLoads state mismatch after restore.
- Export or route audit evidence that cannot be recovered.
- Any route that fails, returns unsafe data, or cannot be validated.

Production signoff is blocked until every recovery gap has an owner, severity, route impact, business impact, and resolution or accepted-risk note.

## Route Coverage

The validation covers these route families:

- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/archived`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/:id/accounting`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/stloads`
- `GET /api/loadboard/loads/reconciliation/failures`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

This document adds no backend route. It is required disaster recovery evidence for Loads production signoff.
