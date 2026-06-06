# Operations Migration Dry-Run Evidence

This release gate verifies the database migration path from the current deployed revision to the candidate revision before production deploy. It is release-signoff evidence only and does not add or change any HTTP route.

## Required Scope

Record the Operations migration dry-run evidence before deploying a candidate revision that depends on new or changed database schema.

Required release fields:

- current deployed revision
- candidate revision
- current git commit
- candidate git commit
- current image digest
- candidate image digest
- current database migration version
- candidate database migration version
- `DATABASE_SCHEMA`
- `RUN_MIGRATIONS`
- database owner
- release owner
- restore-point identifier or approved forward-fix decision
- rollback or forward-fix owner

## Required Checks

The dry run must prove:

1. The database migration path from the current deployed revision to the candidate revision is known.
2. Operations-owned migrations are ordered.
3. Operations-owned migrations are classified.
4. Operations-owned migrations are manifest-verified.
5. Operations-owned migrations are compatible with the deployed application revision.
6. Forward-only migrations have restore-point evidence or a documented forward-fix decision.
7. Compensating migrations have recovery evidence and owner approval.
8. Startup migration behavior matches the configured `RUN_MIGRATIONS` and `DATABASE_SCHEMA` settings.
9. Production startup configuration passes `scripts/operations-production-configuration-check.ps1`.
10. Migration manifest and rollback classification checks pass before release acceptance.

Required commands:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-production-configuration-check.ps1
```

If a database clone, staging database, or approved dry-run target is available, apply the candidate migration set there before production and record:

- target database label
- source backup or restore-point id
- migration start time
- migration finish time
- migration command used
- changed migration files
- query or smoke verification result
- recovery decision

## Route Smoke After Dry Run

After the dry-run migration checks pass, verify route compatibility with read-only Operations smoke:

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `GET /api/operations/observability`

The route smoke must not mutate freight records, create documents, accept tenders, publish to STLoads, alter traffic, or change database state.

## Release Blockers

The release is release blocked when any of these are true:

- ordering drift exists
- missing rollback classification exists
- manifest mismatch exists
- incompatible schema changes are found
- unsafe startup settings are present
- `RUN_MIGRATIONS` is unset, false when the deploy is responsible for migrations, or true on a revision that must not apply migrations
- `DATABASE_SCHEMA` is missing or points outside the approved Saber-owned schema
- forward-only migration lacks restore-point evidence or approved forward-fix recovery evidence
- compensating migration lacks recovery evidence
- current deployed revision or candidate revision is unknown
- the migration dry-run target is not traceable to a backup or restore point
- route documentation in `apiroutes.md` is stale
- evidence contains credentials, tokens, database URLs, private notes, margin, cost, raw SQL values, customer-restricted payloads, or full connection strings

## Evidence Rules

Evidence may include migration filenames, hashes, manifest output, classification output, startup setting names, schema name, revision names, image digests, owner names, pass/fail status, and route smoke result. Evidence must not include credentials, tokens, database URLs, private notes, margin, cost, raw SQL values, customer-restricted payloads, raw provider payloads, or full connection strings.

