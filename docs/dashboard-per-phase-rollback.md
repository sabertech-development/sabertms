# Dashboard Per-Phase Rollback Plan

## Scope

This document defines rollback steps for dashboard release phases. It covers frontend-only rollback, API rollback, migration rollback, and Code Engine revision rollback for v1 production, v1 hardening, and later enhancements. Rollback verification is required before production deploy is considered complete.

## Global Rules

- Stop new writes before rolling back a route or migration that changes dashboard data.
- Preserve company scope, auth, permissions, CSRF, audit, and rate-limit protections during rollback.
- Prefer Code Engine revision rollback for bad container releases when the previous revision is known good.
- Prefer feature removal or UI hiding for frontend-only regressions when backend contracts are still valid.
- Never roll back a migration until the running application revision no longer depends on the migrated schema.
- Verify `GET /api/auth/session`, `/login`, `/dashboard`, and `GET /api/dashboard` after every rollback.

## V1 Production

V1 production rollback protects required operator workflow.

### Frontend-Only Rollback

Use when the dashboard UI regresses but dashboard.v1 route contracts remain valid.

Steps:

1. Revert or disable the affected `/dashboard` UI behavior.
2. Keep route calls to `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/tasks`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/activity`, and `GET /api/dashboard/health` unchanged unless the route contract also changed.
3. Keep auth redirect, dashboard scroll axes, permission-gated columns, inspector selection, and empty-state behavior intact.
4. Run focused frontend tests for the affected section.
5. Run `cargo test --workspace`, `cargo fmt --check`, and `git diff --check`.

Rollback verification:

- `/dashboard` loads for an authenticated user.
- Load Console scrolls horizontally and vertically.
- My Work, Exceptions, Activity, and Operational Health either render permitted records or terse empty states.
- No demo data or placeholder records appear.

### API Rollback

Use when a dashboard API response, action, permission check, or middleware behavior breaks production workflow.

Steps:

1. Stop or avoid the failing frontend action if it can create bad writes.
2. Restore the previous dashboard.v1 response shape for affected routes.
3. Verify company scope and permission checks on affected routes.
4. Re-run route tests for the affected route family.
5. Keep `apiroutes.md` aligned with the restored behavior.

Required v1 API route checks:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/health`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/export`

Rollback verification:

- Denied users stay denied.
- Cross-company records are not visible.
- Mutations still require CSRF.
- Rate limits and audit writers remain wired.
- Action responses include dashboard.v1 bulk feedback where expected.

### Migration Rollback

Use when a migration causes write failure, read failure, tenant-scope risk, or unacceptable performance.

Steps:

1. Confirm the active Code Engine revision no longer depends on the schema being removed.
2. Stop dashboard writes if rollback touches load, task, preference, audit, or layout data.
3. Run the matching rollback SQL from `docs/migration-rollbacks/`.
4. Verify indexes, columns, and tables match the target application revision.
5. Run dashboard route tests and a database smoke test.

Rollback verification:

- `GET /api/dashboard` succeeds against the rolled-back schema.
- Required migrations remaining in place are still recorded in `docs/dashboard-migrations.md`.
- No destructive rollback runs against data needed by the active revision.

### Code Engine Revision Rollback

Use when the deployed image or runtime behavior fails after production deploy.

Steps:

1. Identify the last known good Code Engine revision.
2. Shift traffic back to that revision or redeploy the last known good public-registry image.
3. Use the known public registry flow when rebuilding is required.
4. Do not roll back database migrations until the running revision has been confirmed compatible.
5. Record the failed revision, replacement revision, and smoke result.

Rollback verification:

- `/` reaches the splash/login flow.
- `/login` renders and can authenticate.
- `/dashboard` loads for an authenticated user.
- `GET /api/auth/session` returns the expected session contract.
- `GET /api/dashboard` returns dashboard.v1 data or safe empty sections.

## V1 Hardening

V1 hardening rollback protects production confidence work without disrupting required operator workflow.

Frontend-only rollback:
Disable or revert monitoring panels, hardening-only visual checks, browser-matrix notices, or accessibility affordances that break core dashboard use. Required v1 operator screens must remain available.

API rollback:
Revert hardening-only telemetry, stricter validation, additional warnings, or nonessential response metadata if they break route compatibility. Required dashboard.v1 fields must remain intact.

Migration rollback:
Roll back hardening indexes, telemetry tables, or verification metadata only after confirming no active hardening job writes to them. Prefer leaving harmless additive indexes in place if rollback creates more risk than benefit.

Code Engine revision rollback:
Rollback to the last known good v1 production or hardening revision if monitoring, alerting, or hardening runtime changes cause failed smoke tests.

Rollback verification:

- Required v1 production route family still passes.
- Monitoring rollback does not hide actual route failures.
- Hardening rollback is documented in the incident notes.

## Later Enhancements

Later enhancements are non-v1 and must not risk required operator workflow.

Frontend-only rollback:
Hide or remove the enhancement UI first. Keep the v1 dashboard navigation, Load Console, My Work, Exceptions, Activity, Inspector, and Preferences unchanged.

API rollback:
Disable enhancement-only routes or fields behind compatibility-safe behavior. If an enhancement changed shared routes, restore the v1 dashboard.v1 contract first.

Migration rollback:
Roll back enhancement-only tables, columns, or indexes only after the enhancement code is no longer active. Do not remove shared v1 columns during a later enhancement rollback.

Code Engine revision rollback:
Rollback to the previous stable v1 or hardening revision if the enhancement release affects required operator workflow.

Rollback verification:

- No non-v1 UI remains visible after rollback unless explicitly allowed.
- V1 production smoke checks pass.
- `apiroutes.md` no longer describes disabled enhancement behavior as active.

## Production Deploy Gate

Before production deploy:

1. Confirm the release phase.
2. Confirm rollback type for each changed surface.
3. Confirm matching migration rollback SQL exists when migrations changed.
4. Confirm Code Engine previous revision or previous public-registry image is known.
5. Confirm route smoke commands and expected responses are written down.
6. Confirm local verification passed.

Production deploy is blocked if rollback verification cannot be performed.
