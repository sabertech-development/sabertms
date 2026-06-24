# IFTA Scope Freeze Evidence

## Route Inventory

Browser route: `/ifta`.

API routes:
- `GET /api/finance/ifta`
- `GET /api/finance/ifta/periods/:period_id`
- `POST /api/finance/ifta/periods`
- `PATCH /api/finance/ifta/periods/:period_id`
- `GET /api/finance/ifta/periods/:period_id/versions`
- `GET /api/finance/ifta/periods/:period_id/support`
- `GET /api/finance/ifta/periods/:period_id/evidence`
- `GET /api/finance/ifta/periods/:period_id/recalculate/preview`
- `GET /api/finance/ifta/periods/:period_id/close/preview`
- `GET /api/finance/ifta/periods/:period_id/filing-package`
- `POST /api/finance/ifta/periods/:period_id/recalculate`
- `POST /api/finance/ifta/periods/:period_id/close`
- `GET /api/finance/ifta/periods/:period_id/export`

## API Contract Matrix

All IFTA routes require authenticated Saber session and non-empty company scope. Mutations require `x-sabertms-csrf: finance.v1`, `idempotency-key`, expected version where applicable, route permission, tenant-scoped rows, audit evidence, and stable redacted errors.

## Permission Matrix

Permissions are `finance.ifta.read`, `finance.ifta.write`, `finance.ifta.recalculate`, `finance.ifta.close`, `finance.ifta.export`, `finance.ifta.restricted`, and `finance.ifta.support`.

Role coverage includes `normal_operator`, `finance_manager`, `compliance_reviewer`, `restricted_data_user`, `support_admin`, and `read_only_auditor`.

## Redaction Matrix

Restricted IFTA fields include unit ids, driver ids, fuel purchase refs, trip evidence refs, fuel-card/private data, source document metadata, support diagnostics, audit details, and linked load/customer/carrier context. Users without `finance.ifta.restricted` receive route-safe redaction. Support diagnostics require `finance.ifta.support` and remain support-safe.

## Audit Evidence Matrix

Audit evidence covers list/detail support views, create, amend, evidence, versions, previews, recalculate, close, filing package, export, empty export, permission denial, rate limiting, stale-version conflict, idempotency conflict, redaction decisions, and audit write failures.

Observability signals:
- `ifta_observability_signals`
- `ifta_list_health`
- `ifta_slow_query_ms`
- `ifta_failed_exports_total`
- `ifta_recalculation_failures_total`
- `ifta_closeout_denials_total`
- `ifta_evidence_source_failures_total`
- `ifta_permission_denials_total`
- `ifta_redaction_decisions_total`
- `ifta_stale_version_conflicts_total`
- `ifta_idempotency_conflicts_total`
- `ifta_audit_write_failures_total`

## Negative Test Matrix

Negative paths cover authentication required, missing company scope, permission denial, CSRF failure, missing idempotency, idempotency conflict, stale expected version, duplicate period, overlapping period, closed period immutability, not-ready closeout, support denial, rate limiting, database unavailable, audit failure, export failure, restricted redaction, and no fake/demo rows.

## Export Matrix

Exports cover normal CSV, header-only empty CSV, restricted redaction, denied export, audit failure, generated timestamp, export id, closed period filing package, route-backed filing package, and degraded stable errors.

## Recovery And Runbook Notes

Runbook sections:
- `missing_evidence_runbook`
- `incorrect_jurisdiction_totals_runbook`
- `failed_fuel_matching_runbook`
- `duplicate_fuel_runbook`
- `bad_closeout_runbook`
- `wrong_period_dates_runbook`
- `export_failures_runbook`
- `permission_redaction_questions_runbook`
- `recovery_decision_log`

Recovery workflows cover bad period creation, incorrect evidence attachment, bad recalculation, accidental closeout where policy permits adjustment, failed export, and source-data correction handoff.

## Migration And Backfill Readiness

Readiness checks include `migration_backfill_ready`, malformed jurisdiction summaries, duplicate periods, missing evidence arrays, invalid dates, `closed_period_integrity_check`, role grants, tenant isolation, rollback or forward-fix path, and `redaction_safety_check`.

## Release Smoke Coverage

Smoke coverage is targeted to `/ifta` at:
- `desktop`
- `laptop_tablet`
- `narrow_width`

Smoke checks verify no overlap, no blank page, no raw route/debug copy, no fake data, no unauthorized restricted fields, no broken action affordances, collapsed support details, and no console panic.

## Owner Signoff

`owner_signoff_required`: Finance/compliance owner must sign off on route inventory, API contract matrix, permission matrix, redaction matrix, audit evidence matrix, negative test matrix, export matrix, recovery/runbook notes, migration/backfill readiness, and release smoke coverage before production freeze.
