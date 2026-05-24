# Dashboard Post-Deploy Smoke Test

## Scope

Run this smoke test after every Code Engine dashboard deployment before marking the dashboard release usable.

Required checks:

- Login with a non-admin operator account.
- Verify `GET /api/auth/session` returns the signed-in user and company.
- Verify `/dashboard` completes dashboard load from `GET /api/dashboard`.
- Verify `POST /api/dashboard/refresh` returns a fresh `dashboard.v1` response.
- Verify filters change dashboard rows without clearing unrelated query state.
- Verify inspector opens from a dashboard row and hydrates through `GET /api/dashboard/records/:record_kind/:record_id`.
- Verify permissions hide Operational Health from a non-admin operator.
- Verify one safe action through `POST /api/dashboard/actions/create-task`.
- Verify no demo records, placeholder records, or sample company names appear.
- Record the smoke test result in release notes.

## Release Notes Entry

Record one entry per deployment:

```text
Dashboard smoke test: pass|fail
Environment: code-engine
Revision:
Tester:
Checked routes: /, /login, /dashboard, GET /api/auth/session, GET /api/dashboard, POST /api/dashboard/refresh, GET /api/dashboard/records/:record_kind/:record_id, POST /api/dashboard/actions/create-task
No demo records: yes|no
Notes:
```

## Failure Policy

A failed login, dashboard load, refresh, filters check, inspector hydration, permission check, safe action, demo-record check, or missing release notes entry blocks release.
