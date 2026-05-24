# Dashboard Disaster Recovery Validation

## Scope

Dashboard disaster recovery validation verifies dashboard behavior after database restore or Code Engine rollback.

This checklist must run before production signoff when a restore, rollback, or recovery drill touches Saber TMS dashboard data, runtime configuration, or deployment revision.

## Required Evidence

Record these values for every validation:

- Restore point.
- Database backup identifier.
- Last known good revision.
- Last known good image.
- Active Code Engine revision after recovery.
- Active image digest after recovery.
- Tester.
- Recovery gaps.

## Database Restore Validation

After database restore:

- Verify `GET /api/auth/session` returns the expected signed-in user state.
- Verify `GET /api/dashboard` returns the `dashboard.v1` envelope without demo records.
- Verify `GET /api/dashboard/preferences` returns recovered user preference state or production defaults when preferences were not included in the restore point.
- Verify `PUT /api/dashboard/preferences` can write a safe preference update and that a later `GET /api/dashboard/preferences` returns the same value.
- Verify `GET /api/dashboard/activity` returns company-scoped activity rows from the restored data set.
- Verify `GET /api/dashboard/health` shows database health to an admin operator.
- Verify `GET /api/dashboard/export` remains permission-gated and writes audit metadata.
- Verify tenant scoping still prevents cross-company reads.

## Code Engine Rollback Validation

After Code Engine rollback:

- Confirm traffic is on the last known good revision.
- Confirm the active image is the last known good image.
- Verify `/`, `/login`, and `/dashboard` render.
- Verify `GET /api/auth/session` does not leak session state.
- Verify `GET /api/dashboard` returns a valid `dashboard.v1` response or the standard authenticated error contract.
- Verify `POST /api/dashboard/refresh` does not write duplicate data.
- Verify inspector hydration through `GET /api/dashboard/records/:record_kind/:record_id`.
- Verify `GET /api/dashboard/export` still enforces export permission and rate limiting.

## Preference Recovery

Preference recovery covers:

- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- saved layouts
- layout order
- column order
- panel state
- inspector state

If preference data is missing after restore, production defaults are acceptable only when the recovery notes record the gap and no operator data crosses company boundaries.

## Audit Data Recovery

Audit data recovery covers:

- dashboard preference changes
- refresh events
- stream polling
- inspector actions
- bulk actions
- loadboard pushes
- exports
- rate-limit events

Audit rows must remain company-scoped and sanitized after restore. Missing audit rows inside the restore gap must be recorded as recovery gaps before production signoff.

## Recovery Gaps

Record every recovery gap with:

- affected route
- affected company
- affected data class
- user impact
- whether the gap blocks production signoff
- follow-up owner

Production signoff is blocked when restore or rollback validation cannot verify auth, company scope, preference recovery, audit data recovery, dashboard load, export controls, or the active Code Engine revision.
