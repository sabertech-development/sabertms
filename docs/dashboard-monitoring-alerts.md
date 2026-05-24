# Dashboard Monitoring Alerts

## Scope

Dashboard monitoring alerts cover production health for the operator dashboard after Code Engine deployment.

Alerted signals:

- Route error rate for dashboard API routes.
- Route latency for dashboard API routes.
- Stale data on dashboard load, refresh, stream, and health surfaces.
- Loadboard failures during STLoads handoff.
- Database failures during dashboard reads, writes, refresh, and health checks.

## Performance Budget

Alert thresholds stay tied to the dashboard performance budget:

- `GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, and `GET /api/dashboard/activity` should stay inside the dashboard load-test p95 target.
- `POST /api/dashboard/refresh` should stay inside the refresh p95 target and should not return stale section warnings for healthy dependencies.
- `GET /api/dashboard/health` should report provider failure before operators lose core dashboard access.
- `GET /api/dashboard/stream` should not exceed the polling response budget or report repeated stale counts.
- `POST /api/dashboard/actions/push-loadboard` should alert on repeated loadboard failures or high rejection/error rates.

## Alert Owners

- Ops owner: Code Engine availability, route error rate, route latency, stale deployment revision, and post-deploy smoke-test failures.
- Backend owner: dashboard route errors, dashboard response contracts, refresh failures, stream failures, and action failures.
- Loadboard owner: STLoads loadboard failures, STLoads latency, STLoads unavailable responses, and push-loadboard rejection spikes.
- Database owner: database failures, slow dashboard queries, connection failures, migration-related dashboard errors, and stale data caused by query/storage issues.

## Release Gate

Dashboard release is blocked when monitoring alerts are missing for route error rate, route latency, stale data, loadboard failures, or database failures.

Monitoring setup must name alert owners before production signoff.
