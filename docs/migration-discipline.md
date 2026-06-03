# Migration Discipline

Saber TMS migrations live in `backend/migrations` and are applied by SQLx when `RUN_MIGRATIONS=true`.

## Production Rule

Applied migrations must never be edited. Any production schema change requires a new numbered migration. Treat a migration file as immutable once it has been deployed to Code Engine, a shared development database, or any production-like database.

## Checklist

1. Naming: use the next four-digit prefix and a concise snake_case purpose, for example `0018_add_lane_indexes.sql`.
2. Idempotency: prefer `create table if not exists`, `alter table ... add column if not exists`, `create index if not exists`, and guarded updates.
3. Extensions: create PostgreSQL extensions with `create extension if not exists`; document why the extension is needed.
4. Schema search path: keep statements compatible with `DATABASE_SCHEMA` and the runtime `search_path`; avoid hard-coding `public.` unless the object intentionally belongs in `public`.
5. Tenant safety: add or preserve `company_name` filtering/indexing for company-owned search data.
6. Rollback classification: add the migration to `docs/migration-rollback-classification.md` as `reversible`, `compensating`, or `forward-only`, and name the restore point requirement plus tested recovery path.
7. Rollback notes: include a short SQL comment when a change is destructive, hard to reverse, or depends on a data backfill.
8. Historical guard: after adding a new migration, update `docs/migration-manifest.sha256` with the new file hash. Do not change existing manifest lines unless intentionally repairing a pre-deploy mistake.

## Local Guard

Run this from the repository root before shipping schema work:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
```

The manifest script compares all manifest-recorded migration files against their SHA256 hashes and fails when a historical migration was edited or removed. The rollback classification script compares every file in `backend/migrations` against `docs/migration-rollback-classification.md` and fails when a migration has no classification, no restore point requirement, no tested recovery path, or no route documentation for the release gate.
