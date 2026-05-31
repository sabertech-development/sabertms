# Tracking Migration Rollback Plan

This plan is backed by `backend/migrations/0079_tracking_query_indexes.sql`, rollback SQL in `docs/migration-rollbacks/0079_tracking_query_indexes.sql`, and verification script `scripts/tracking-migration-verify.ps1`.

STLoads remains the loadboard of record. Tracking migration work must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Scope

Task 1 covers tracking tables, load events, indexes, GPS pings, check calls, customer updates, exceptions, notification links, and route-facing tracking query behavior.

Current implemented tracking migration:

- `backend/migrations/0079_tracking_query_indexes.sql`

Current rollback artifact:

- `docs/migration-rollbacks/0079_tracking_query_indexes.sql`

Current verification artifact:

- `scripts/tracking-migration-verify.ps1`

## Rollback Rules

- Prefer forward fixes for index regressions when data is safe.
- For index-only regressions, deploy an application revision that can tolerate slower tracking reads, then run `docs/migration-rollbacks/0079_tracking_query_indexes.sql`.
- Never remove `loads`, `load_events`, GPS ping evidence, check-call evidence, customer update evidence, exception evidence, notification links, attachment evidence, or audit rows as part of emergency rollback.
- Back up production before migrations that touch tracking tables, events, GPS pings, check calls, customer updates, exceptions, notification links, provider settings, geofences, attachments, or audit rows.
- Run rollback only against the intended database/schema and record database owner approval, backup id, migration id, operator, timestamp, and affected route family.

## Production Data Safety

`0079_tracking_query_indexes.sql` is index-only and additive. Rollback drops only indexes created by that migration. It does not delete tracking rows, mutate event payloads, change company scope, remove customer update records, remove exception records, or alter STLoads state.

Any future tracking migration that backfills, rewrites, narrows, deletes, or rekeys production tracking evidence must be classified as destructive or irreversible unless it includes a tested restore path and row-level reconciliation evidence.

## Irreversible Steps

The current tracking index migration has no irreversible data step.

Future irreversible steps must name:

- migration file
- affected table or event family
- production data risk
- owner
- backup or restore evidence
- feature flag or code rollback behavior
- business approval

## Verification Before Deployment

Before deployment:

1. Apply migration in a restored or production-like database.
2. Run `scripts/tracking-migration-verify.ps1 -DatabaseUrl $env:DATABASE_URL`.
3. Confirm required tracking indexes exist.
4. Confirm load tracking indexes keep `company_name` in the index definition.
5. Run tracking backend route tests with `cargo test -p broker-backend --bin broker-backend tracking_`.
6. Smoke read and mutation routes after deploy: list, detail, events, check-call, ETA, GPS retry, export, and dashboard.

Release is blocked if verification fails, rollback SQL is missing, the backup id is unknown, irreversible steps are unnamed, or tenant-scoped tracking reads cannot be confirmed.
