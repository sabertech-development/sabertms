# Loads Performance Budgets

## Scope

Loads performance budgets define target response times, row-count expectations, load testing evidence, and production signoff risks for the Loads tab. The budgets cover list, detail, refresh, export, STLoads handoff, browser table rendering, and company-scoped query behavior.

Missing evidence, unexplained latency regression, cross-company isolation failure, unbounded export behavior, elevated error rate, or Code Engine resource pressure is a release blocker.

## Route Coverage

Load testing and budget checks must cover these routes and browser workflows:

- `/loads`
- `/loads?limit={1-100}&cursor={offset}`
- `/loads?selected_id={load_id}&inspector=open`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

Mutation routes are tested in staging with bounded records, idempotency checks, and audit verification. Destructive or external-provider actions must use safe test loads.

## Load Targets

List target: `GET /api/loadboard/loads` returns the first usable page with p95 under 700 ms and p99 under 1500 ms for the operating company profile at limit 25. Filtered list requests for status, owner, customer, carrier, origin, destination, pickup, delivery, document state, tracking state, accounting state, STLoads state, search text, and sort must stay under p95 900 ms and p99 2000 ms.

Detail target: `GET /api/loadboard/loads/:id` returns summary, stops, carrier, tracking, document, accounting, STLoads, and audit-ready fields with p95 under 800 ms and p99 under 1800 ms for the operating company profile.

Refresh target: browser refresh of `/loads` reuses the current list query and returns a stable table update with p95 under 900 ms and p99 under 2000 ms. Refresh must preserve selected row and inspector context when the selected load remains in the returned page.

Export target: `GET /api/loadboard/loads/export` starts response streaming with p95 under 2000 ms and completes within the configured export timeout for permitted export sizes. Export must enforce max rows, selected-id restrictions, company scope, and audit writing before production signoff.

STLoads target: `POST /api/loadboard/stloads/push?load_id={load_id}` returns accepted, queued, rejected, or retryable failure state with p95 under 1500 ms and p99 under 3500 ms when STLoads is healthy. STLoads timeout, rate-limit, unavailable, partial failure, and rejected states must not block unrelated Loads list or detail reads.

Browser table target: `/loads` renders and scrolls the current page without visible row-height jumps. Virtualized table rendering must keep keyboard selection against the full returned page and preserve horizontal scroll.

## Maximum Expected Row Counts

Small company:

- 100 active loads
- 500 historical loads
- 250 load events
- 100 documents
- 50 STLoads records

Operating company:

- 5,000 active loads
- 50,000 historical loads
- 100,000 load events
- 25,000 documents
- 10,000 STLoads records

Large company:

- 50,000 active loads
- 500,000 historical loads
- 1,000,000 load events
- 250,000 documents
- 100,000 STLoads records

Stress profile:

- 100,000 active loads
- 1,000,000 historical loads
- 2,000,000 load events
- 500,000 documents
- 250,000 STLoads records

The stress profile is a planning ceiling, not a normal production target. If production reaches this size, database indexes, pagination depth, export limits, archival strategy, and Code Engine CPU and memory allocation must be reviewed before release signoff.

## Test Scenarios

List:

- First page, middle page, and last bounded page.
- Broad empty search blocked or safely empty.
- Status, owner, customer, carrier, location, date window, document, tracking, accounting, and STLoads filters.
- Sort by updated, load, status, customer, pickup, delivery, carrier, rate, margin, owner, and STLoads state.
- Selected row preserved when present and cleared when absent.

Detail and inspector:

- Summary section.
- Stops section.
- Carrier assignment section.
- Tracking section.
- Documents section.
- Messages and tasks references.
- Accounting section with and without accounting permission.
- STLoads section with posted, failed, queued, withdrawn, rate-limited, unavailable, and partial states.
- Audit section.

Refresh:

- Normal refresh.
- Backend unavailable after existing rows.
- Partial section failure.
- STLoads unavailable.
- Pagination refresh.
- Inspector hydration refresh.

Export:

- Permitted export with filters.
- Selected-id export.
- Max-row cap.
- Permission-denied export.
- Export audit failure.

STLoads:

- Healthy push.
- Validation rejection.
- Rate limit.
- Timeout.
- Remote unavailable.
- Partial success.
- Duplicate idempotency key.

Isolation:

- Two companies with overlapping load numbers, customers, carriers, owners, locations, references, and STLoads ids.
- Verify every Loads route returns only authenticated company data.
- Verify no query uses a null-company fallback to broaden results.

## Evidence To Record

Record results before production signoff:

- test date
- git commit or image tag
- environment
- Code Engine revision
- database size
- company-scoped row counts
- route or browser workflow
- scenario
- request count
- concurrency
- p50
- p95
- p99
- max latency
- error rate
- timeout count
- database CPU
- database memory
- Code Engine CPU
- Code Engine memory
- export row count
- STLoads remote status
- bottleneck
- remediation owner
- release decision

Any bottleneck must name the route, query, index, provider, export path, browser workflow, or Code Engine resource involved.

## Performance Risks

Known risk areas:

- Deep offset pagination can become expensive as historical load volume grows.
- Export size and selected-id filters can create long-running queries.
- STLoads response latency can make push actions appear slow even when Saber data is healthy.
- Tracking and document readiness depend on related event and document tables.
- Accounting fields must remain permission-gated while avoiding duplicate query work.
- Browser table scroll can regress when row heights become unstable.
- Company-scope filters must remain first-class predicates in every query.

Mitigation:

- Keep `limit` capped at 100.
- Keep export rows capped and audited.
- Keep company scope in every Loads query.
- Use the indexes in `0024_loads_query_indexes.sql`.
- Use `EXPLAIN (ANALYZE, BUFFERS)` for slow list, detail, event, document, and export plans.
- Keep STLoads unavailable states scoped to STLoads controls.
- Use Code Engine metrics and database metrics together when diagnosing regressions.

## Production Signoff

Production signoff requires:

- performance evidence recorded for small company, operating company, and large company profiles
- p95 and p99 targets met or approved with a named remediation owner
- error rate under 1 percent for read routes and under 2 percent for external STLoads workflows
- no cross-company result leakage
- no unbounded export
- no demo or placeholder rows
- no missing route documentation
- no missing migration or index evidence
- no unresolved Code Engine CPU, memory, restart, or readiness risk

Failure of any signoff item is a release blocker until resolved or explicitly accepted by engineering, operations, and business owners.
