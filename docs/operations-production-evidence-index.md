# Operations Production Evidence Index

This index is the release evidence map for the Saber TMS Operations section. It links production readiness, smoke tests, disaster recovery, recovery drills, incident response, visual contract, accessibility, performance, rollback, migration validation, permissions, exports, accepted Operations release gaps, and deploy evidence.

STLoads remains the loadboard of record.

## Evidence Rules

- Each evidence item must name owner, cadence, last verified date, command or script path, route impact, and release blocker status.
- Evidence must be refreshed before a production deploy or marked as a release blocker.
- Evidence must not include credentials, tokens, private notes, raw provider payloads, contact details, precise coordinates, margin, cost data, database URLs, authorization headers, cookies, or SQL stack traces.
- Demo evidence may use only the approved `info@xyzxpressltd.com` demo company. Other signed-up accounts must remain free of demo data.
- Route evidence must keep `apiroutes.md` current for every implemented API route.

## Required Evidence Index

| Evidence Area | Artifact | Owner | Cadence | Last Verified Date | Command Or Script | Route Impact | Release Blocker Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| readiness review | docs/operations-production-readiness-review.md | engineering | every release | 2026-06-02 | scripts/operations-production-readiness-check.ps1 | GET /api/operations/command-center, GET /api/operations/observability, GET /api/operations/audit, GET /api/operations/activity, and Operations browser routes | blocker when missing or stale |
| smoke tests | docs/operations-production-smoke-tests.md | QA | every release | 2026-06-02 | scripts/operations-production-smoke-check.ps1; scripts/operations-local-smoke.ps1; npm run test:e2e:search; npm run test:e2e:operations; npm run test:e2e:operations:cold | /operations, /search, /dashboard, /loads, /loads/new, /tasks, /load-boards, /tracking, /edi, /documents, /document-templates, /customers, /shippers, /assets, /carriers, /locations | blocker when failed |
| post-deploy smoke | docs/operations-post-deploy-browser-smoke.md | DevOps | every deploy | 2026-06-02 | scripts/operations-post-deploy-browser-smoke-check.ps1 | public route, login route, protected Operations routes, health APIs | blocker when failed |
| Command Center final release acceptance gate | docs/command-center-final-release-acceptance-gate.md | Operations Command Center release owner | every release | 2026-06-12 | scripts/command-center-final-release-acceptance-gate.ps1; npm run test:command-center:release-gate; e2e/operations_post_deploy_smoke.spec.ts | GET /api/operations/command-center, Command Center selected-row hydration routes, Command Center mutation routes, POST /api/operations/exports, GET /api/operations/observability, GET /api/operations/audit, and GET /api/operations/activity | blocker when route docs, route-backed actions, exports, smoke, permissions, performance, accessibility, audit, rollback, no-demo-data, raw-code, unreachable-button, evidence freshness, or signoff owner checks fail |
| Command Center scope freeze | docs/command-center-scope-freeze.md | Operations Command Center release owner | every freeze or blocker exception | 2026-06-12 | npm run test:command-center:release-gate; npm run test:e2e:post-deploy:operations; cargo test -p broker-frontend command_center -- --nocapture; cargo test -p broker-backend command_center -- --nocapture | Command Center route families are frozen; no new API route is added by the freeze record | blocker when new Command Center feature scope is added without blocker classification, route docs, tests, and owner approval |
| live Code Engine log review | docs/operations-code-engine-log-review.md | DevOps | every deploy | 2026-06-06 | scripts/operations-code-engine-log-review-check.ps1 | GET /api/operations/command-center, GET /api/operations/observability, GET /api/operations/audit, GET /api/operations/activity, POST /api/operations/exports, and protected Operations browser routes | blocker when unresolved panics, repeated 500s, auth loops, migration errors, export failures, or unsafe permission loops appear |
| live browser-console Operations check | docs/operations-live-browser-console-check.md | QA | every deploy | 2026-06-06 | scripts/operations-live-browser-console-check.ps1; npm run test:e2e:operations | /operations, GET /api/auth/session, GET /api/operations/command-center, POST /api/operations/exports | blocker when console errors, WASM panics, disposed signals, failed-resource loops, auth loops, raw 403 spam, or broken Operations controls appear |
| disaster recovery | docs/operations-disaster-recovery-validation.md | database | quarterly and before high-risk release | 2026-06-02 | scripts/operations-disaster-recovery-check.ps1 | auth, operations, loadboard, tender, tracking recovery routes | blocker when unverified |
| recovery drills | docs/operations-recovery-drill-evidence.md | operations | quarterly | 2026-06-02 | scripts/operations-recovery-drill-check.ps1 | Operations recovery and smoke verification routes | blocker when stale |
| incident response | docs/operations-incident-response-runbook.md | operations | every release and incident review | 2026-06-02 | scripts/operations-incident-runbook-check.ps1 | GET /api/operations/command-center, GET /api/operations/observability, GET /api/operations/audit, GET /api/operations/activity, loads, tenders, tracking | blocker when missing |
| visual contract | docs/operations-visual-contract.md | frontend | every UI release | 2026-06-02 | cargo test --workspace | Operations page shells and shared dark visual contract | blocker when violated |
| visual regression baselines | docs/operations-visual-regression-baselines.md | frontend | every UI release | 2026-06-03 | npm run test:e2e:visual-regression | Operations and Network browser route baselines | blocker when stale, missing, or failed |
| accessibility | docs/operations-browser-accessibility-gates.md | frontend | every UI release | 2026-06-02 | scripts/operations-browser-accessibility-check.ps1 | Operations browser routes and controls | blocker when failed |
| performance | docs/operations-performance-budgets.md | engineering | every release and after query changes | 2026-06-02 | scripts/operations-performance-budget-check.ps1 | Operations list, export, bulk review, observability, and route latency budgets | blocker when over budget |
| Code Engine rollback | docs/operations-code-engine-rollback-runbook.md | DevOps | every deploy | 2026-06-02 | scripts/operations-code-engine-rollback-check.ps1 | Code Engine revision rollback and protected route verification | blocker when previous image or compatibility is unknown |
| migration manifest | docs/migration-manifest.sha256 | database | every migration | 2026-06-02 | scripts/check-migration-manifest.ps1 | all migration-backed API routes | blocker when hash drift exists |
| migration rollback classification | docs/migration-rollback-classification.md | database | every migration | 2026-06-02 | scripts/check-migration-rollback-classification.ps1 | all migration-backed API routes | blocker when any migration lacks class or recovery path |
| Operations migration dry-run evidence | docs/operations-migration-dry-run-evidence.md | database | every migration release | 2026-06-06 | scripts/operations-migration-dry-run-check.ps1; scripts/check-migration-manifest.ps1; scripts/check-migration-rollback-classification.ps1; scripts/operations-production-configuration-check.ps1 | GET /api/auth/session, GET /api/operations/command-center, GET /api/operations/observability, and migration-backed Operations routes | blocker when ordering drift, missing rollback classification, manifest mismatch, incompatible schema changes, unsafe startup settings, or missing restore-point evidence exists |
| permission regression | docs/operations-permission-regression-matrix.md | security | every release | 2026-06-02 | scripts/operations-permission-regression-check.ps1 | Operations read, write, export, bulk, admin, and visibility routes | blocker when failed |
| operator-safe error copy | apiroutes.md | engineering | every release and error-path change | 2026-06-06 | scripts/operations-error-copy-check.ps1 | Operations API errors, Operations browser error states, export failures, degraded provider states, auth, permission, validation, rate limit, and database unavailable paths | blocker when unsafe copy or missing docs are found |
| exports governance | apiroutes.md | security | every release and export change | 2026-06-02 | cargo test -p broker-backend operations_export_controls_contract_requires_permission_redaction_audit_limits_and_docs | POST /api/operations/exports and export audit routes | blocker when redaction, audit, or retention evidence is missing |
| production configuration | docs/operations-production-configuration-validation.md | DevOps | every deploy | 2026-06-02 | scripts/operations-production-configuration-check.ps1 | startup, auth session, command center, observability | blocker when unsafe config exists |
| customer-safe degradation copy | docs/operations-customer-safe-degradation-copy.md | operations | every release and incident review | 2026-06-02 | cargo test -p broker-backend operations_customer_safe_degradation_copy | observability, notifications, exports, incidents, portals | blocker when restricted copy leaks |
| accepted Operations release gaps | docs/operations-production-evidence-index.md | release owner | every release | 2026-06-06 | scripts/operations-production-evidence-check.ps1; scripts/operations-production-readiness-check.ps1 | Operations browser routes, Operations API routes, export routes, admin-only subroutes, and deferred format support | blocker when any accepted gap lacks owner, reason, user impact, risk level, mitigation, follow-up target, or approval |
| deploy evidence | apiroutes.md | DevOps | every deploy | 2026-06-02 | npm run test:e2e | login, search, protected Operations routes, STLoads warning path | blocker when smoke or route docs fail |

## Accepted Operations Release Gaps

Accepted Operations release gaps are intentionally deferred Operations scope that is allowed to ship only when the release owner records enough evidence for a safe go/no-go decision. Examples include unsupported export formats, admin-only subroutes not surfaced in the panel, or browser checks that are deferred because the route is intentionally disabled for the release.

Every accepted gap must record owner, reason, user impact, risk level, mitigation, follow-up target, and approval. The release is blocked when any accepted gap lacks owner, mitigation, or approval. Accepted gaps must not be used to waive broken auth, cross-company leaks, missing route documentation, failed migrations, unsafe exports, unreachable enabled buttons, placeholder data, or restricted-data exposure.

| Gap | Owner | Reason | User Impact | Risk Level | Mitigation | Follow-Up Target | Approval |
| --- | --- | --- | --- | --- | --- | --- | --- |
| none accepted for current evidence package | release owner | no intentionally deferred Operations scope recorded | none | none | no mitigation required | next Operations release review | release owner approval required before any future gap is accepted |

## Release Blockers

Production release is blocked when any required artifact is missing, any command fails, any route documentation is stale, any migration lacks rollback classification, any smoke route is blank or unstable, any control is unreachable, any operation bypasses auth, tenant scope, permissions, CSRF, idempotency, audit, retention, or visibility rules, any accepted gap lacks owner, mitigation, or approval, or any evidence contains restricted data.

## Required Verification Commands

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-production-evidence-check.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-error-copy-check.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-code-engine-log-review-check.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-live-browser-console-check.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-migration-dry-run-check.ps1
powershell -ExecutionPolicy Bypass -File scripts/operations-production-readiness-check.ps1 -SkipCargo
powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
npm run test:e2e:search
npm run test:e2e:operations
npm run test:e2e:visual-regression
npm run test:e2e:operations:cold
npm run test:e2e:post-deploy:operations
cargo test --workspace
npm run test:e2e
```
