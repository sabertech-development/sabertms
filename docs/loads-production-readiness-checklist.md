# Loads Production Readiness Checklist

## Scope

- Browser routes: `/loads`, `/loads/:load_id`, `/loads/new`, `/loads/:load_id/documents`, `/loads/:load_id/accounting`, `/tracking?load_id={load_id}`.
- Backend routes: `GET /api/loadboard/loads`, `GET /api/loadboard/loads/:id`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/export`.
- STLoads routes: `POST /api/loadboard/stloads/push?load_id={load_id}`.
- Planned load-owned sections: events, documents, accounting, tracking, carrier assignment, bulk actions, STLoads withdraw/retry/events.

## Release Blockers

- Placeholder or demo load data renders in production.
- Unauthenticated users can reach load data.
- Missing permission gates for rates, margin, exports, documents, accounting, admin actions, or STLoads handoff.
- A user can read or mutate another company's load.
- Route documentation differs from frontend or backend route usage.
- New migrations lack rollback notes or risk classification.
- Applied migrations are edited in place.
- Load mutations do not return machine-readable error codes.
- Code Engine smoke checks fail.
- Required tests fail.

## Required Checks

- `cargo fmt`
- `cargo test -p broker-frontend`
- `cargo test -p broker-backend`
- `git diff --check`

## Auth And Permissions

- Verify `GET /api/auth/session` succeeds only for a valid session.
- Verify `/loads` redirects or blocks unauthenticated access.
- Verify load reads and mutations are scoped by company.
- Verify `search.loads` is required for load access.
- Verify `search.export` or `search.admin` is required for exports.
- Verify `search.documents` is required for document actions.
- Verify `search.accounting` is required for accounting fields and actions.
- Verify STLoads push requires an explicit permission gate before production use.

## Route Documentation

- Update `apiroutes.md` before adding, renaming, or removing any Loads route.
- Keep the Loads UI Backend Route Inventory current.
- Keep Loads frontend contract tests aligned with route documentation.
- Keep Loads backend route contract tests aligned with implemented routes.
- Record planned routes separately from implemented routes.

## Migration And Rollback

- Add a migration note for every schema change.
- Include rollback steps for each migration.
- Classify migration risk before deploy.
- Confirm indexes exist for load list filters, sort fields, tenant scoping, and foreign keys.
- Confirm migrations run cleanly against the target database.

## Code Engine Smoke Paths

- `GET /`
- `GET /login`
- `GET /loads`
- `GET /loads?selected_id={load_id}&inspector=open`
- `GET /api/health`
- Authenticated `GET /api/auth/session`
- Authenticated `GET /api/loadboard/loads`
- Authenticated `GET /api/loadboard/loads?limit=25&status=covered`
- Authenticated `GET /api/loadboard/loads/export`
- Authenticated `GET /api/loadboard/loads/:id`
- Authenticated test-company `POST /api/loadboard/loads`
- Authenticated test-company `PATCH /api/loadboard/loads/:id/status`
- Safe test-only `POST /api/loadboard/stloads/push?load_id={load_id}`

Use `docs/loads-post-deploy-smoke-test.md` and `scripts/loads-post-deploy-smoke.ps1` for the full post-deploy smoke procedure, expected authenticated and unauthenticated responses, and rollback triggers.

## Evidence

- Date:
- Git commit:
- Image tag:
- Code Engine revision:
- Tester:
- Result:
- Notes:
