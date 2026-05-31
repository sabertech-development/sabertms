# Tracking performance targets

Tracking performance targets define the maximum acceptable latency, tested data volume, load-test scenarios, evidence requirements, and release blockers for the `/tracking` workspace and tracking-owned API routes. These targets apply to company-scoped production data only. No demo rows, synthetic map points, fake GPS pings, or placeholder events may be used as signoff evidence.

## Latency targets

| Surface | Target | Route or workflow |
| --- | ---: | --- |
| List load | 800 ms p95 | `GET /api/loadboard/loads/tracking?limit=100` |
| Filter response | 500 ms p95 | `GET /api/loadboard/loads/tracking?tracking_state=late_risk&limit=100` |
| Sort response | 700 ms p95 | `GET /api/loadboard/loads/tracking?sort=updated_desc&limit=100` |
| Mutation response | 900 ms p95 | Tracking write dry-run or test-approved mutation endpoint |
| Inspector hydration | 700 ms p95 | `GET /api/loadboard/loads/:id/tracking` and `GET /api/loadboard/loads/:id/tracking/events` |
| Map load | 1500 ms p95 | map panel route or browser timing for permitted map hydration |
| GPS retry response | 1000 ms p95 | `POST /api/loadboard/loads/:id/tracking/gps/retry` in a test-approved environment |
| Export generation start | 1500 ms p95 | `GET /api/loadboard/loads/tracking/export` response start |

Every surface must also record p99, maximum latency, request count, error rate, timeout count, concurrency, database CPU, database memory, Code Engine CPU, Code Engine memory, tested commit, tested image, tested database, test date, and release decision.

## Volume targets

| Volume | Target |
| --- | --- |
| Active tracking load volume | 25,000 active tracking loads per company |
| Event history size | 1,000 tracking events per load |
| High-volume event history test | 1,000 events on at least 100 selected active loads |
| Default page size | 100 rows maximum |
| Export cap | `LOADS_EXPORT_MAX_ROWS` |
| Concurrent operators | 50 active tracking users |
| Concurrent mutations | 25 tracking write requests per minute per company |

## Required load-test scenarios

1. `tracking-list`: open the default active tracking view at the maximum page size.
2. `tracking-filter`: filter by stale, no GPS, late risk, exception, and check-call due views.
3. `tracking-sort`: sort by updated time, pickup window, delivery window, carrier, customer, ETA, and risk state where the route supports the field.
4. `tracking-mutation`: run test-approved ETA, check-call, location, milestone, exception, customer-update, and carrier-update requests with CSRF, idempotency, expected timestamp, and audit verification.
5. `tracking-inspector`: hydrate tracking detail, events, check calls, GPS rows, exceptions, customer updates, audit rows, and related tasks for selected rows.
6. `tracking-map`: measure permitted map hydration without inventing route geometry or fake coordinates.
7. `tracking-gps-retry`: retry eligible GPS or provider failures and confirm the outbox/audit response stays inside target.
8. `tracking-export`: start a tracking export at allowed row caps and verify export audit evidence is written.
9. `tracking-high-volume-history`: hydrate selected loads with 1,000 tracking events and verify pagination or bounded response behavior.

## Query-plan expectations

- Company scope must be the first high-selectivity condition for list, detail, dashboard, events, and export queries.
- Tracking list and export queries must remain bounded by route pagination, export caps, rate limits, and company-scoped indexes.
- High-volume event history reads must page, stream, or otherwise remain bounded. They must not load unbounded event history into memory.
- Inspector hydration must not fan out into unbounded per-row queries.
- Export generation must start within target and must not build unrestricted company history in memory.

## Evidence requirements

Each performance run must write or attach a `TrackingPerformanceEvidence` record with:

- run id
- environment
- base URL
- company
- actor
- tested commit
- tested image
- tested database
- scenario name
- route or workflow
- p50, p95, p99, and max latency
- request count
- error rate
- timeout count
- concurrency
- active tracking load count
- event count per tested load
- export row count where relevant
- query-plan notes
- bottleneck notes
- remediation owner
- release decision

## Production readiness gate

Block production readiness when performance targets are not met.

Release is blocked when any required scenario exceeds its p95 target, p99 shows unacceptable tail latency, error rate is above 1 percent, timeout rate is non-zero for required routes, query plans bypass company-scoped indexes, export starts require unbounded memory construction, high-volume event history cannot be bounded, or evidence is missing for the tested commit/image/database.

Performance failures must be fixed, retested, and recorded before the Tracking tab is marked production-ready.
