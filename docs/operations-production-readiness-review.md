# Operations Production Readiness Review

This review is an executable release gate for the Saber TMS Operations section. It is backed by `scripts/operations-production-readiness-check.ps1` and backend test `operations_release_readiness_review_has_executable_release_gate`.

STLoads remains the loadboard of record.

The production evidence index is `docs/operations-production-evidence-index.md`. Run `powershell -ExecutionPolicy Bypass -File scripts/operations-production-evidence-check.ps1`, `powershell -ExecutionPolicy Bypass -File scripts/operations-code-engine-log-review-check.ps1`, `powershell -ExecutionPolicy Bypass -File scripts/operations-live-browser-console-check.ps1`, `powershell -ExecutionPolicy Bypass -File scripts/operations-migration-dry-run-check.ps1`, and `powershell -ExecutionPolicy Bypass -File scripts/operations-error-copy-check.ps1` before release to verify required readiness, smoke, live Code Engine log review, live browser-console Operations check, Operations migration dry-run evidence, disaster recovery, recovery drill, incident response, visual contract, accessibility, performance, rollback, migration, permission, export, configuration, operator-safe error copy, and deploy evidence remains linked.

## Accepted Operations Release Gaps

Accepted Operations release gaps are intentionally deferred Operations scope recorded in the production evidence index. This includes unsupported export formats, admin-only subroutes not surfaced in the panel, or disabled workflows that are intentionally outside the current release.

Each accepted gap must include owner, reason, user impact, risk level, mitigation, follow-up target, and approval. The release is blocked when an accepted gap lacks owner, mitigation, or approval. Accepted gaps cannot approve broken auth, cross-company leaks, missing route documentation, failed migrations, unsafe exports, unreachable enabled buttons, placeholder data, or restricted-data exposure.

## Required Route Evidence

The release review must verify these Operations route families are documented, tested, authenticated, company scoped, permission checked, observable, and rollback-safe:

- `GET /api/operations/command-center`
- `GET /api/operations/exceptions`
- `POST /api/operations/exceptions`
- `PATCH /api/operations/exceptions/:exception_id`
- `POST /api/operations/exceptions/:exception_id/assign`
- `POST /api/operations/exceptions/:exception_id/escalate`
- `POST /api/operations/exceptions/:exception_id/resolve`
- `POST /api/operations/exceptions/:exception_id/reopen`
- `GET /api/operations/preferences`
- `PUT /api/operations/preferences`
- `GET /api/operations/saved-views`
- `PUT /api/operations/saved-views`
- `DELETE /api/operations/saved-views/:view_id`
- `GET /api/operations/sla-rules`
- `POST /api/operations/sla-rules`
- `GET /api/operations/activity`
- `GET /api/operations/visibility-contract`
- `GET /api/operations/observability`
- `POST /api/operations/bulk-review`
- `GET /api/operations/audit`

## Required Smoke Coverage

Smoke tests per operations tab must cover authenticated page load, company-scoped data reads, permission denial, empty state, error state, and one safe primary workflow where the tab owns an action:

- `/search`
- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/ltl-orders`
- `/edi`
- `/documents`
- `/document-templates`

Smoke evidence must use production-like company-scoped data or approved seeded demo data for `info@xyzxpressltd.com` only. Other signed-up accounts must remain free of demo data.

## Migration Validation

Production readiness requires migration validation before deployment. Run `powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1`, `powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1`, and `powershell -ExecutionPolicy Bypass -File scripts/operations-migration-dry-run-check.ps1`, then record the migration set, manifest hash evidence, database owner, rollback class, restore point evidence, tested recovery path, rollback or forward-fix decision, startup settings, current deployed revision, candidate revision, and any irreversible migration risk.

## Required Evidence

- `cargo test --workspace` passes for backend and frontend tests.
- `cargo fmt` has been run.
- `git diff --check` reports no whitespace errors.
- `apiroutes.md` is current for every implemented Operations route.
- `docs/operations-production-evidence-index.md` links every required production evidence artifact with owner, cadence, last verified date, command or script path, route impact, and release blocker status.
- accepted Operations release gaps, if any, include owner, reason, user impact, risk level, mitigation, follow-up target, and approval.
- `scripts/operations-production-evidence-check.ps1` passes.
- `scripts/operations-code-engine-log-review-check.ps1` passes after post-deploy smoke and blocks release on unresolved WASM panics, backend panics, repeated 500s, auth loops, migration errors, export failures, unsafe permission loops, or unsanitized log evidence.
- `scripts/operations-live-browser-console-check.ps1` passes and live browser evidence proves `/operations` has no uncaught browser errors, WASM panics, disposed-signal errors, failed-resource loops, raw 403 spam, auth redirect loops, broken controls, or restricted data in sanitized console evidence and screenshots.
- `scripts/operations-migration-dry-run-check.ps1` passes and dry-run evidence proves the current deployed revision, candidate revision, migration path, manifest, rollback classification, restore-point or recovery evidence, and `RUN_MIGRATIONS` plus `DATABASE_SCHEMA` startup behavior are safe for release.
- `scripts/operations-error-copy-check.ps1` passes.
- `scripts/check-migration-manifest.ps1` passes.
- `scripts/check-migration-rollback-classification.ps1` passes against `docs/migration-rollback-classification.md`.
- Operations observability covers route logs, metrics, alerts, owners, and response steps.
- Smoke tests per operations tab are recorded with environment, actor, company, route evidence, and result.
- Auth, permission, company-scope, idempotency, CSRF where applicable, redaction, audit, and stable error behavior are verified.

## Signoff Requirements

Production readiness requires:

- engineering signoff for code, tests, route contracts, frontend state handling, idempotency, CSRF where applicable, and audit evidence
- operations signoff for dispatcher workflow, smoke tests per operations tab, runbook, post-deploy monitoring, and incident response
- database signoff for migration validation, query safety, indexes, backup/restore, and rollback or forward-fix plan
- security signoff for permissions, privacy, redaction, tenant isolation, customer visibility, and restricted fields
- business signoff for workflow correctness, accepted residual risk, and release decision

Each signoff must name owner, date, environment, commit, image digest when applicable, migration set, route evidence, test output, remaining risks, and release decision.

## Release Blockers

The Operations section is release blocked by missing smoke tests per operations tab, failed tests, failed migration validation, missing route documentation, placeholders, no placeholder data violations, no unreachable buttons violations, broken auth, cross-company leaks, permission bypass, missing observability, unsafe rollback, failed `apiroutes.md` review, missing signoff, exposed restricted fields, an accepted Operations release gap without owner, mitigation, or approval, or any UI action that appears enabled without a working authorized route.
