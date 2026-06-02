# Operations Performance Budgets

This gate defines performance budgets for the Saber TMS Operations section. It covers route response time, browser rendering, refresh behavior, export limits, search response, bulk-action review, realistic row-count targets, regression thresholds, and load-test evidence for production volumes.

## Covered Routes And Surfaces

Browser surfaces:

- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`
- `/document-templates`
- `/customers`
- `/carriers`
- `/shippers`
- `/locations`
- `/assets`

Operations API routes:

- `GET /api/operations/command-center`
- `GET /api/operations/exceptions`
- `GET /api/operations/activity`
- `GET /api/operations/audit`
- `GET /api/operations/observability`
- `GET /api/operations/saved-views`
- `GET /api/operations/sla-rules`
- `GET /api/operations/reason-codes`
- `GET /api/operations/handoffs`
- `GET /api/operations/supervisor-reviews`
- `GET /api/operations/data-quality`
- `POST /api/operations/bulk-review`
- `POST /api/operations/exports`

## Maximum Acceptable Latency

| Surface | Budget |
| --- | --- |
| API latency for list and command-center reads | p95 under 750 ms and p99 under 1500 ms for healthy dependencies. |
| API latency for detail, audit, activity, saved view, SLA, reason-code, handoff, supervisor, and data-quality reads | p95 under 900 ms and p99 under 1800 ms for healthy dependencies. |
| Initial render | first usable Operations table or empty state under 2500 ms on supported desktop browsers. |
| Refresh | p95 under 1200 ms while preserving existing rows until replacement data arrives. |
| Search | p95 under 750 ms for narrowed searches and broad-search rejection under 200 ms. |
| Export | export request acknowledgement under 1500 ms and bounded result creation without unbounded memory growth. |
| Bulk-action review | p95 under 1000 ms for 250 selected records and p99 under 2500 ms for 1000 selected records. |
| Inspector hydration | p95 under 750 ms when the selected record is present in the current response. |
| Error and degraded states | visible operator-safe response under 1000 ms after route failure is detected. |

## Row-Count Targets

Performance evidence must use production-like company-scoped data. The gate requires no placeholder data, no demo rows for normal-account evidence, no generated fake records, no browser-invented records, and no unscoped fixtures.

Minimum row-count targets:

- 10,000 loads.
- 5,000 open tasks.
- 5,000 load board handoff or webhook records.
- 5,000 tracking rows with event history.
- 2,500 EDI tenders with event history.
- 10,000 documents.
- 1,000 document templates or generated document records.
- 5,000 customers.
- 10,000 carriers.
- 5,000 shippers.
- 10,000 locations.
- 5,000 assets.
- 25,000 Operations activity or audit records.
- 1,000 records selected for bulk-action review.
- 500 rows requested for export, matching the current export cap.

## Required Load-Test Scenarios

Run these load-test scenarios before production release:

- Command center default queue with no filters.
- Command center filtered by module, owner, severity, due window, customer, and carrier.
- Cross-module search with allowed two-or-more-character terms.
- Broad one-character search rejection.
- Exceptions list by severity, owner, and module.
- Activity feed, audit ledger, handoffs, saved views, SLA rules, reason codes, supervisor reviews, and data-quality reads.
- Bulk-action review for 250 and 1000 selected records.
- Export request for command center, exceptions, and data-quality datasets.
- Dashboard, loads, tasks, load boards, tracking, EDI, documents, document templates, customers, carriers, shippers, locations, and assets first render and refresh.

Every run must record p50, p95, p99, max latency, request count, error rate, timeout count, concurrency, row count, export row count where relevant, database CPU, database memory, Code Engine CPU, Code Engine memory, query-plan notes, bottleneck notes, tested commit, tested image, tested database, test date, remediation owner, and release decision.

## Regression Thresholds

Release is release blocked when:

- p95 latency regresses more than 20 percent from the accepted baseline.
- p99 latency regresses more than 30 percent from the accepted baseline.
- Error rate exceeds 1 percent on required scenarios.
- Timeout count is non-zero on required routes.
- Any query plan bypasses company-scoped indexes for production-volume list, search, audit, or export work.
- Export builds unbounded in-memory result sets.
- Bulk-action review cannot explain affected, skipped, and blocked counts inside the budget.
- Browser rendering causes table layout shifts, overlapping controls, lost selection, or unusable narrow-screen scrolling.
- Performance remediation introduces placeholder data, browser-invented records, cross-company leakage, weakened permission checks, missing audit evidence, or broken STLoads boundaries.
- Evidence is missing for the tested commit, image, database, row counts, or release decision.

## Observability Alignment

The performance gate must align with `GET /api/operations/observability` and these metrics:

- `operations_route_latency_ms`
- `operations_failed_actions_total`
- `operations_queue_depth`
- `operations_stale_records_total`
- `operations_idempotency_retries_total`
- `operations_webhook_failures_total`
- `operations_auth_failures_total`
- `operations_provider_outage_total`

Alert thresholds for route latency, failed actions, queue depth, stale records, auth failure spikes, and provider outage must be reviewed against accepted p95 and p99 performance evidence.

## Completion Evidence

This gate is complete when:

- The budgets above are documented in `apiroutes.md`.
- The repeatable checker passes.
- Focused backend coverage proves the document and checker stay aligned.
- Load-test evidence exists for production volumes before release.
- Any accepted exception has owner, reason, expiry date, route, affected workflow, mitigation, and business acceptance.

## Repeatable Script

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-performance-budget-check.ps1
```

The script verifies that this budget document and `apiroutes.md` stay aligned. It does not replace real load-test execution, but it blocks documentation drift and missing route coverage.
