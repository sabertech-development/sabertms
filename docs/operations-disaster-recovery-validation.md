# Operations Disaster Recovery Validation

This gate validates that Saber TMS Operations can be recovered without losing company scope, audit history, exception history, or route integrity. It covers Code Engine, PostgreSQL, STLoads dependencies, and the Operations routes that dispatchers use after recovery.

## Recovery Targets

- RTO: restore authenticated Operations read access within 60 minutes of a declared production recovery event.
- RPO: restore Operations, audit, exception, load, task, tracking, EDI, document, customer, carrier, shipper, location, and asset data to within 15 minutes of the last durable backup or replicated database checkpoint.
- The recovery point must preserve tenant boundaries and must not introduce demo data into normal company accounts.
- Recovery is release blocked when RTO, RPO, company scope, audit history, or exception history cannot be verified.

## Backup Validation

- Confirm PostgreSQL backup age, backup completion status, encryption status, and retention window before a production release.
- Confirm the backup contains Operations source tables, audit event tables, exception tables, user preference tables, legal hold tables, document metadata tables, and STLoads linkage fields.
- Confirm backup evidence is recorded outside the application database with timestamp, operator, database identifier, and backup artifact identifier.
- Confirm secrets are not stored in backup validation notes, route documentation, logs, or test artifacts.

## Restore Validation

- Restore to an isolated recovery database or approved staging database before cutting traffic back to production.
- Run migration validation with `powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1`.
- Validate `GET /api/auth/session` returns the expected restored user/company scope.
- Validate `GET /api/operations/command-center` returns company-scoped Operations work without placeholder rows or browser-invented records.
- Validate `GET /api/operations/audit` returns restored actor, company, route, record id, old value, new value, reason, correlation id, and timestamp evidence.
- Validate `GET /api/operations/exceptions` returns restored severity, owner, reason, blocking status, next action, due time, and audit references.

## Migration Rollback

- Classify each pending migration as reversible, forward-only with compensating migration, or blocked until a restore point exists.
- Before rollback, capture Code Engine revision, image digest, database migration version, and route smoke results.
- Roll back database changes only from a verified backup or approved compensating migration.
- Roll back Code Engine to the last healthy Saber TMS image and preserve the previous revision identifier in the incident record.
- Re-run smoke verification after rollback before operators resume production work.

## Smoke Verification

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `GET /api/operations/audit`
- `GET /api/operations/exceptions`
- `GET /api/operations/activity`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tracking`
- `/operations`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`

Each check must use authenticated recovery credentials from the approved secret manager. Credentials must never be committed, pasted into route docs, or stored in recovery notes.

## Audit And Exception History

- Select at least one restored audit event for a load, task, EDI tender, tracking update, document action, load board action, and Operations exception.
- Confirm the restored audit record keeps actor, company, route, record type, record id, operation, before/after values, reason, correlation id, and timestamp.
- Select at least one restored exception in each severity class available in the restored data.
- Confirm exception history keeps owner, reason code, blocking status, next action, due time, escalation state, and linked audit references.
- Confirm unauthorized users cannot view restricted audit fields, contact details, coordinates, cost data, margin, private notes, credentials, or override details after restore.

## Manual Recovery Steps

1. Declare the incident and record start time, owner, affected modules, Code Engine revision, image digest, database identifier, and current migration version.
2. Freeze risky mutations: bulk actions, destructive deletes, automated STLoads publish, webhook retry, auto tender decisions, OCR retry, auto dispatch, and auto close.
3. Verify latest PostgreSQL backup or replica checkpoint and record backup artifact evidence.
4. Restore database to an isolated recovery target and run migration validation.
5. Point a recovery environment at the restored database and run smoke verification.
6. Validate audit history and exception history restoration.
7. Roll Code Engine to the selected healthy image or promote the recovery image after smoke checks pass.
8. Re-enable safe Operations actions first, then provider-backed actions after STLoads, EDI, tracking, and document providers are healthy.
9. Record RTO, RPO, skipped checks, blockers, customer-safe status language, and final recovery signoff.

## Release Blockers

- Missing backup evidence.
- Restore target cannot authenticate users by company scope.
- Audit history does not restore.
- Exception history does not restore.
- Migration rollback path is unclear or unverified.
- Smoke verification fails.
- STLoads linkage is broken or points to the wrong company.
- Recovery notes expose credentials, tokens, private notes, restricted contact data, coordinates, cost data, margin, or raw provider payloads.

STLoads remains the loadboard of record. Disaster recovery validation must not create, publish, withdraw, retry, book, close, or mutate STLoads records unless the recovery incident owner explicitly authorizes that action and the action is recorded in audit history.
