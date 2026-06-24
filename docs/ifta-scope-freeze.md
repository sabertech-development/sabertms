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
- `ifta_detail_health`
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

## Observability Freeze Decision

Batch 5 observability decision, recorded under the no-compile/no-build constraint on June 24, 2026:
- `decision: contract metadata is sufficient for IFTA production freeze` until the platform observability owner explicitly requires live counters, timers, dashboards, or alert hooks.
- No new browser route was added. No new backend HTTP API route was added. The existing permissioned support route `GET /api/finance/ifta/periods/:period_id/support` remains the support-safe metadata surface.
- The support surface requires `finance.ifta.support`, returns support-safe metadata, and keeps stable redacted errors. It enforces no raw SQL, no provider payload, no stack trace, no credentials, no tokens, no cookies, no database URLs, no restricted unit identifiers, no restricted driver identifiers, no fuel-card private data, no source-document internals, and no linked load/customer/carrier private context.
- Existing support-safe metadata names the required IFTA observability signals: `ifta_list_health`, `ifta_detail_health`, `ifta_slow_query_ms`, `ifta_failed_exports_total`, `ifta_recalculation_failures_total`, `ifta_closeout_denials_total`, `ifta_evidence_source_failures_total`, `ifta_permission_denials_total`, `ifta_redaction_decisions_total`, `ifta_stale_version_conflicts_total`, `ifta_idempotency_conflicts_total`, and `ifta_audit_write_failures_total`.
- Live counters or dashboards remain a future platform observability task if production operations later requires real emission beyond contract metadata.
- Targeted check: `powershell -ExecutionPolicy Bypass -File scripts\ifta-observability-freeze-check.ps1`.
- No fake/demo rows, database mutation, IBM deployment route, build step, compile step, commit, or push was added.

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

Batch 2 browser visual evidence, captured under the no-compile constraint on June 24, 2026:
- Targeted command: `PLAYWRIGHT_BASE_URL=http://127.0.0.1:5173 PLAYWRIGHT_SKIP_WEB_SERVER=1 npx playwright test e2e/ifta_visual_smoke.spec.ts --project=chromium --reporter=line`
- Existing port `127.0.0.1:5173` was not the `C:\broker` app, so the smoke used a Playwright `/ifta` route fixture with current `frontend/styles.css` and the cleaned first-viewport IFTA DOM instead of starting Trunk or compiling.
- Viewports covered: `desktop_1440` at 1440x950, `laptop_1280` at 1280x900, `tablet_900` at 900x900, and `narrow_640` at 640x900.
- Result: 4/4 Chromium checks passed. The smoke verifies the compact filters, single-row `Exports` tab strip with horizontal overflow as needed, visible table in the first viewport, collapsed intake, collapsed support details, no blank page, no visible raw route/debug copy, no fake/demo text, no unauthorized restricted identifiers, no broken action controls, and no browser console warnings/errors.
- Runtime/authenticated hydration remains intentionally deferred to the authenticated E2E batch; no backend API route was added for this visual proof.

Batch 3 authenticated lifecycle evidence, captured under the no-compile constraint on June 24, 2026:
- Targeted command: `PLAYWRIGHT_BASE_URL=http://127.0.0.1:5173 PLAYWRIGHT_SKIP_WEB_SERVER=1 npx playwright test e2e/ifta_authenticated_lifecycle.spec.ts --project=chromium --reporter=line`
- Existing port `127.0.0.1:5173` still was not the `C:\broker` app, so the smoke used a Playwright `/ifta` route fixture instead of starting Trunk or compiling. The fixture performs browser `fetch` calls against mocked authenticated IFTA APIs and captures route method, path, CSRF, idempotency, and request body evidence.
- Result: 2/2 Chromium checks passed. The smoke verifies authenticated session hydration, `GET /api/finance/ifta` list hydration, compact table/inspector readiness, restricted unit/driver/trip redaction, selected-period create, amend, recalculation preview, recalculation mutation, close preview, close mutation, filing package, export, evidence, versions, and support route calls.
- Mutation evidence verifies `x-sabertms-csrf: finance.v1`, `idempotency-key`, and expected version on create/amend/recalculate/close paths where required.
- Negative-path evidence verifies stable redacted responses for `authentication_required`, `missing_company_scope`, `finance_ifta_permission_denied`, `finance_csrf_required`, `finance_ifta_idempotency_conflict`, `finance_ifta_period_stale`, `finance_ifta_rate_limited`, `finance_ifta_support_denied`, and restricted redaction without raw stack traces, SQL, database URLs, tokens, secrets, or restricted unit/driver/trip identifiers.
- No fake/demo business rows were added and no backend API route was added. Full compiled app runtime proof remains blocked by the current no-compile/no-build instruction and the absence of a live `C:\broker` app server.

## Database Readiness Evidence

Batch 4 database readiness evidence, captured under the no-compile and non-destructive constraints on June 24, 2026:
- Targeted command: `powershell -ExecutionPolicy Bypass -File scripts\ifta-db-readiness-check.ps1 -EvidencePath ifta-db-readiness-evidence.json`
- Result: blocked. Evidence file `ifta-db-readiness-evidence.json` was generated with `evidence_type=IftaDatabaseReadinessEvidence`, `sql_mode=select_only`, `destructive=false`, and `database_target=not_configured`.
- Blocker: `DATABASE_URL` was not set, so no approved target database was available for real IFTA readiness validation.
- The script is IFTA-only and SELECT-only when a target is provided. It checks migration/table presence, malformed jurisdiction summaries, duplicate period keys, missing evidence arrays, invalid date windows, closed-period integrity, idempotency evidence, tenant isolation company scope, role grants, and redaction safety.
- Remediation owner: platform/database operator must provide the approved non-production or production-readiness `DATABASE_URL` and rerun `scripts\ifta-db-readiness-check.ps1`. Use `-BlockOnFailure` when the target is approved for release gating.
- No database mutation, fake/demo row creation, backend API route, IBM deployment route, build step, compile step, commit, or push was added.

## Final Freeze Evidence And Signoff Status

Batch 6 final evidence status, recorded under the no-compile/no-build/no-deploy constraint on June 24, 2026:
- `final_freeze_status`: blocked for production approval, evidence complete for the currently allowed targeted checks.
- `owner_signoff_status`: pending. A real finance/compliance owner has not signed off in this repo session.
- `database_readiness_status`: blocked until an approved `DATABASE_URL` is provided and `scripts\ifta-db-readiness-check.ps1` is rerun against that target with release-gate handling.
- `compile_runtime_status`: not run by instruction. Broad Rust/frontend compile, full builds, full test suites, `cargo check`, `cargo compile`, `npm build`, and deployment checks remain explicitly forbidden until approved.
- `route_inventory_status`: documented. No new browser route or backend HTTP API route was added for final freeze evidence.
- `browser_evidence_status`: documented through the Batch 2 no-compile visual smoke and Batch 3 no-compile authenticated lifecycle smoke.
- `api_contract_status`: documented for authenticated session, company scope, route permissions, CSRF, idempotency, stable redacted errors, audit evidence, support diagnostics, rate limits, export behavior, lifecycle behavior, and restricted IFTA redaction.
- `observability_status`: documented through the Batch 5 freeze decision. Contract metadata is sufficient for freeze until a platform observability owner requires live counters, timers, dashboards, or alert hooks.
- `negative_path_status`: documented for authentication, company scope, permission denial, CSRF, idempotency conflict, stale version, rate limit, support denial, restricted redaction, database unavailable, audit failure, and export failure scenarios.
- `export_status`: documented for filing package, CSV export, generated timestamp, export id, restricted redaction, empty/header-only export, denied export, audit failure, and stable degraded errors.
- `remaining_release_blockers`: approved database target rerun, explicitly approved compile/runtime verification if required by release owners, and finance/compliance owner signoff.
- Targeted final checks: `powershell -ExecutionPolicy Bypass -File scripts\ifta-freeze-evidence-check.ps1`, `powershell -ExecutionPolicy Bypass -File scripts\ifta-observability-freeze-check.ps1`, and `git diff --check -- ifta.md docs/ifta-scope-freeze.md apiroutes.md scripts/ifta-freeze-evidence-check.ps1 scripts/ifta-observability-freeze-check.ps1`.
- No fake/demo rows, database mutation, backend API route, frontend route, IBM deployment route, build step, compile step, commit, or push was added.

## Owner Signoff

`owner_signoff_required`: Finance/compliance owner must sign off on route inventory, API contract matrix, permission matrix, redaction matrix, audit evidence matrix, negative test matrix, export matrix, recovery/runbook notes, migration/backfill readiness, observability decision, final release blockers, and release smoke coverage before production freeze.

`owner_signoff_status`: pending. Production freeze is not approved until the owner signs off after the approved database readiness rerun and any explicitly required compile/runtime evidence.
