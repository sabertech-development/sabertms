# Load Boards retention controls

Control document: `docs/loadboards-retention-controls.md`

Load Boards retention controls define how Saber TMS enforces the Load Boards retention policy without deleting operational evidence during normal request handling.

STLoads remains the load board of record. These controls govern local Saber TMS evidence in `load_events`, `search_audit_log`, handoff read models, webhook read models, sync error queues, reconciliation evidence, and redacted technical metadata.

## Enforcement model

Retention cleanup must run as a scheduled cleanup task, Code Engine job, or operations-controlled database job. It must not run inside operator request routes.

The job must be:

- company-scoped
- batch-limited
- dry run capable
- audited to `search_audit_log`
- traceable to an approved run id
- limited to expired retention windows
- blocked by hold precheck failures
- reviewed before destructive execution

## Required gates

Every cleanup run requires these gates before deletion, anonymization, compaction, or detachment:

1. dry run completed with row counts by evidence class
2. approval gate recorded by an authorized operations or compliance reviewer
3. company scope confirmed
4. retention window expired
5. hold precheck completed
6. legal hold check clear
7. regulatory retention hold check clear
8. unresolved STLoads reconciliation check clear
9. open sync error check clear
10. customer, carrier, claim, billing, insurance, settlement, and security dispute checks clear
11. audit evidence written to `search_audit_log`
12. affected `load_events` evidence reviewed for retained route, actor, company, timestamp, and correlation id

## Evidence classes

The cleanup run must report counts for:

- handoff payloads
- webhook events
- sync errors
- reconciliation records
- redacted technical metadata
- audit snapshots

Rows that are skipped by any gate must remain queryable and must record a skip reason in run evidence.

## Runbook

1. Run dry run for one company and one evidence class.
2. Review counts, oldest timestamp, newest timestamp, and hold-skip totals.
3. Attach the dry-run output to release or operations evidence.
4. Receive approval from operations or compliance.
5. Execute one batch with a maximum row limit.
6. Verify post-run counts and skipped rows.
7. Record completion evidence in `search_audit_log`.
8. Stop the job if a hold, reconciliation, sync error, or dispute gate fails.

## Route impact

This adds no backend route. Existing affected read and mutation routes retain their current behavior. Cleanup is separate from:

- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/webhooks/status`
- `POST /api/loadboard/loads/reconciliation/run`
- `GET /api/loadboard/loads/reconciliation/failures`

## Release blocker

Load Boards retention enforcement is blocked if the scheduled cleanup task, Code Engine job, or operations-controlled database job cannot prove company scope, batch limits, dry run behavior, approval gate evidence, hold precheck behavior, audit evidence, and post-run verification.
