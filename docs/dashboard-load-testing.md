# Dashboard Load Testing

## Scope

Dashboard load testing covers the operator-facing dashboard API and browser workflow under realistic company-scoped record volumes. It verifies initial load, refresh, filters, pagination, and exports before production deploy.

Load testing is required for dashboard release readiness. Missing evidence, unexplained latency regression, cross-company isolation failure, or elevated error rate is a release blocker.

## Route Coverage

Load tests must cover these routes:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/health`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/export`

Routes that mutate dashboard state are not stress-tested with destructive production data. Mutation routes are tested in staging with bounded operator flows and audit verification.

## Load Targets

Initial load target: `GET /api/dashboard` returns the first usable dashboard response with p95 under 1200 ms and p99 under 2500 ms for the operating company profile.

Refresh target: `POST /api/dashboard/refresh` completes with p95 under 1500 ms and p99 under 3000 ms when refreshing summary, loads, exceptions, tasks, health, and activity.

Filters target: filtered `GET /api/dashboard` and section routes complete with p95 under 900 ms and p99 under 2000 ms for status, owner, exception, date, customer, carrier, loadboard scope, and search text filters.

Pagination target: `GET /api/dashboard/loads?limit=25&cursor={offset}` keeps p95 under 700 ms and p99 under 1500 ms through deep but bounded cursor windows.

Exports target: `GET /api/dashboard/export` starts response streaming with p95 under 2000 ms and finishes within the configured export timeout for permitted export sizes.

## Company-Scoped Record Volumes

Small company:

- 100 loads
- 25 exceptions
- 50 tasks
- 250 activity records
- 50 documents
- 50 messages

Operating company:

- 5,000 loads
- 500 exceptions
- 1,500 tasks
- 20,000 activity records
- 10,000 documents
- 10,000 messages

Large company:

- 50,000 loads
- 5,000 exceptions
- 15,000 tasks
- 250,000 activity records
- 100,000 documents
- 100,000 messages

Cross-company isolation:

- Seed at least two companies with overlapping load numbers, customer names, carrier names, owner emails, and activity text.
- Verify every dashboard route returns only the authenticated company scope.
- Verify no query uses a null-company fallback to broaden results.

## Test Scenarios

Initial load:

- Warm cache and cold cache runs.
- User with standard operations permission.
- User without admin health permission.
- User with export permission.

Refresh:

- Normal refresh with all sections available.
- Partial provider failure returning route warnings.
- Stale health source returning retryable state.

Filters:

- Status and severity filters.
- Owner filters.
- Pickup and delivery date windows.
- Customer and carrier filters.
- Loadboard scope filters.
- Text search with common and rare terms.

Pagination:

- First page.
- Middle page.
- Last available page.
- Cursor beyond available data.
- Selected record preserved when present and cleared when absent.

Exports:

- Loads export.
- Exceptions export.
- Permission-denied export.
- Export with filters applied.

## Evidence To Record

Record results in production documentation before release:

- test date
- git commit or image tag
- environment
- database size
- company-scoped record volumes
- route
- scenario
- request count
- concurrency
- p50
- p95
- p99
- max latency
- error rate
- timeout count
- database CPU and memory notes
- application CPU and memory notes
- bottleneck
- remediation owner
- release decision

Any bottleneck must name the route, query, index, provider, export path, or browser workflow involved.

## Production Gate

Dashboard load testing is complete only when:

- all required routes have recorded results
- initial load, refresh, filters, pagination, and exports meet target thresholds
- realistic company-scoped record volumes were tested
- cross-company isolation passed
- bottlenecks are recorded with owners
- release blockers are resolved or explicitly deferred outside v1 production scope
