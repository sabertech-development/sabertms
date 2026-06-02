# Operations Recovery Drill Evidence

This gate defines the quarterly restore drill evidence required before Saber TMS Operations can be treated as production ready. The drill proves that Operations can be restored from backup, validated against restored company scope, and returned to operator use with evidence stored outside the application database.

## Cadence

- Run one quarterly restore drill for Operations.
- Run an extra drill after any major database topology change, backup policy change, migration sequence change, Code Engine deployment model change, or provider integration change that affects STLoads, EDI, tracking, documents, or Operations audit data.
- Store the drill record in approved external evidence storage, such as the company compliance repository, ticketing system, or object storage bucket owned by operations governance.
- Do not store the drill evidence record inside the Saber TMS application database.

## Required Evidence

Each drill record must include timestamped evidence for:

- drill id
- drill owner
- drill started at
- drill completed at
- source environment
- recovery environment
- backup artifact
- restore target
- PostgreSQL database identifier
- migration version
- tested git commit
- tested container image digest
- Code Engine revision
- tested secret reference names only
- smoke results
- RTO
- RPO
- skipped checks
- blockers
- accepted gaps
- engineering signoff
- operations signoff
- database signoff
- security signoff
- business signoff

## Restore Drill Procedure

1. Open the recovery drill record in the approved external evidence location and record the drill start timestamp.
2. Identify the backup artifact, source database, restore target, current migration version, tested git commit, tested image digest, and Code Engine revision.
3. Restore PostgreSQL to an isolated recovery target that cannot serve live production traffic.
4. Run migration validation with `powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1`.
5. Start or point a recovery environment at the restored database.
6. Confirm `GET /api/auth/session` returns the expected restored user and company scope.
7. Confirm `GET /api/operations/command-center` returns restored company-scoped Operations work.
8. Confirm `GET /api/operations/audit` returns restored actor, company, route, record id, before and after values, reason, correlation id, and timestamp evidence.
9. Confirm `GET /api/operations/exceptions` returns restored severity, owner, reason, blocking status, next action, due time, and audit references.
10. Confirm `GET /api/loadboard/loads`, `GET /api/loadboard/loads/tenders`, and `GET /api/loadboard/loads/tracking` return only records scoped to the restored company.
11. Run the Operations production smoke check with `powershell -ExecutionPolicy Bypass -File scripts/operations-production-smoke-check.ps1`.
12. Record RTO, RPO, skipped checks, blockers, accepted gaps, and final signoff.

## Evidence Storage Rules

- Evidence must be stored outside the application database.
- Evidence must never contains credentials.
- Evidence must never include restricted payloads.
- Evidence must reference secret names only, never secret values.
- Evidence must reference provider payload ids only, never provider payload bodies.
- Evidence must not include restricted customer data, contact details, coordinates, cost data, internal-only notes, payment data, auth headers, cookies, API keys, or database URLs.
- Evidence screenshots must be cropped or redacted when restricted values are visible.
- Evidence logs must be redacted before storage.

## Smoke Results

The drill smoke evidence must include:

- route checked
- expected result
- actual result
- response status
- company scope result
- timestamp
- operator
- skipped reason when skipped
- blocker when failed

Required route checks:

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `GET /api/operations/audit`
- `GET /api/operations/exceptions`
- `GET /api/operations/activity`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tracking`
- `/operations`
- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`
- `/document-templates`

## Release Blockers

Recovery drill evidence is release blocked when:

- no quarterly restore drill evidence exists
- evidence is not timestamped
- evidence is stored only inside the application database
- backup artifact is missing
- restore target is missing
- migration version is missing
- Code Engine revision is missing
- smoke results are missing
- RTO or RPO is missing
- skipped checks are not explained
- blockers are unresolved
- required signoff is missing
- company scope cannot be proven after restore
- audit history or exception history cannot be proven after restore
- evidence contains credentials or restricted payloads

STLoads remains the loadboard of record. A recovery drill must not create, publish, withdraw, retry, book, close, or mutate STLoads records unless the drill owner explicitly approves that action and the action is recorded in audit history.
