# Command Center Final Release Acceptance Gate

This is the Command Center-specific production-ready gate. It blocks release when required route documentation, route-backed actions, exports, post-deploy smoke, permissions, performance, accessibility, audit evidence, rollback evidence, no demo data, no raw API codes, no unreachable buttons, signoff, or evidence freshness is missing or stale.

## Gate Scope

The gate covers:

- route documentation for every Command Center read, write, hydration, export, and release-support route
- route-backed actions, including owner assignment, review, escalation, snooze, update request, exception resolution, handoff retry, exception handoff, linked task creation, severity policy editing, incident mode, customer priority override, workload balancing, and shift closeout
- exports through `POST /api/operations/exports`
- post-deploy smoke through `scripts/operations-post-deploy-browser-smoke-check.ps1` and `e2e/operations_post_deploy_smoke.spec.ts`
- permissions, CSRF, idempotency, redaction, and audit evidence
- performance and accessibility evidence for dense Command Center operator workflows
- rollback evidence and migration safety evidence
- no demo data outside approved demo accounts
- no raw API codes, raw route labels, stack traces, provider payloads, private notes, margin, cost, coordinates, credentials, or tokens
- no unreachable buttons or no-op Command Center actions

## Required Route Inventory

- `GET /api/operations/command-center`
- `GET /api/operations/command-center/:item_id/activity`
- `GET /api/operations/command-center/:item_id/audit`
- `GET /api/operations/command-center/:item_id/audit/export`
- `GET /api/operations/command-center/:item_id/related-records`
- `GET /api/operations/command-center/:item_id/permitted-actions`
- `GET /api/operations/command-center/:item_id/source-summary`
- `GET /api/operations/command-center/:item_id/internal-comments`
- `POST /api/operations/command-center/:item_id/internal-comments`
- `POST /api/operations/command-center/:item_id/assign-owner`
- `POST /api/operations/command-center/:item_id/mark-reviewed`
- `POST /api/operations/command-center/:item_id/escalate`
- `POST /api/operations/command-center/:item_id/snooze`
- `POST /api/operations/command-center/:item_id/request-update`
- `POST /api/operations/command-center/:item_id/resolve-exception`
- `POST /api/operations/command-center/:item_id/retry-handoff`
- `POST /api/operations/command-center/:item_id/exception-handoff`
- `POST /api/operations/command-center/:item_id/exception-handoff/:handoff_id/decision`
- `POST /api/operations/command-center/:item_id/create-linked-task`
- `GET /api/operations/command-center/severity-policies`
- `POST /api/operations/command-center/severity-policies`
- `GET /api/operations/command-center/incident-mode`
- `POST /api/operations/command-center/incident-mode`
- `POST /api/operations/command-center/customer-priority-override`
- `GET /api/operations/command-center/workload-balancing`
- `GET /api/operations/command-center/shift-closeout`
- `POST /api/operations/command-center/shift-closeout`
- `POST /api/operations/exports`
- `GET /api/operations/exports/:export_id/download`
- `GET /api/operations/observability`
- `GET /api/operations/audit`
- `GET /api/operations/activity`

## Required Evidence Paths

The release packet must include current evidence for:

- `apiroutes.md`
- `docs/operations-post-deploy-browser-smoke.md`
- `e2e/operations_post_deploy_smoke.spec.ts`
- `scripts/operations-post-deploy-browser-smoke-check.ps1`
- `docs/operations-browser-accessibility-gates.md`
- `docs/operations-performance-budgets.md`
- `docs/operations-code-engine-rollback-runbook.md`
- `docs/operations-production-evidence-index.md`
- `docs/command-center-final-release-acceptance-gate.md`
- `scripts/command-center-final-release-acceptance-gate.ps1`

## Evidence Freshness

`command_center_evidence_freshness_days` is 14 days. Any release evidence older than this threshold is stale unless the signoff owner records a dated exception with reason, user impact, mitigation, and follow-up target. Stale evidence creates a release blocker.

## Signoff

`command_center_signoff_owner` must be present in the release packet and must name the accountable owner for Command Center release acceptance. The signoff must cover engineering, operations, security, database/migration, and business readiness. Missing signoff owner or incomplete signoff creates a release blocker.

## Release Blockers

`command_center_release_blockers` are created when any of these are true:

- any required route is missing from `apiroutes.md`
- any route-backed action lacks permission, CSRF, idempotency, redaction, or audit documentation
- exports, post-deploy smoke, accessibility, performance, rollback, or audit evidence is missing
- evidence freshness exceeds `command_center_evidence_freshness_days`
- signoff_owner is missing or incomplete
- Command Center shows placeholder rows, demo leakage, no-op buttons, unreachable buttons, raw API codes, raw route labels, raw provider payloads, private notes, margin, cost, coordinates, stack traces, credentials, or tokens
- deployed smoke, route documentation drift, permission, accessibility, performance, rollback, or export checks fail

The release is blocked until every blocker has an owner, reason, user impact, risk level, mitigation, follow-up target, and approval, or until the underlying evidence passes.

## Repeatable Gate

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/command-center-final-release-acceptance-gate.ps1
```

Or:

```powershell
npm run test:command-center:release-gate
```

The gate is documentation and verification only. It adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.
