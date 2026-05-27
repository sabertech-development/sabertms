# EDI tender performance targets

EDI tender performance targets define maximum acceptable latency, tested data volumes, load test scenarios, evidence requirements, and production readiness blockers for the `/edi` workspace and EDI tender API routes.

STLoads remains the loadboard of record. These targets govern local Saber TMS EDI tender reads, reviews, response handling, exports, and local load creation only. They do not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Latency Targets

| Target | Requirement |
| --- | --- |
| list load time | `GET /api/loadboard/loads/tenders` returns the first usable page with p95 under 750 ms and p99 under 1500 ms at limit 50 for the operating company profile. |
| filter response time | Customer, partner, status, owner, deadline, lane, mode, equipment, pricing state, capacity state, duplicate state, validation state, EDI/API state, and search text filters return p95 under 900 ms and p99 under 2000 ms. |
| sort response time | Deadline, updated time, customer, partner, status, owner, lane, and stable id tie-breaker sorts return p95 under 900 ms and p99 under 2000 ms. |
| mutation latency | Accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation resolution, and local load creation commands return p95 under 1000 ms and p99 under 2500 ms when dependencies are healthy. |
| inspector hydration time | `GET /api/loadboard/loads/tenders/:tender_id`, events, related load context, validation rows, duplicate state, response history, payload metadata, and partner state hydrate the inspector with p95 under 1000 ms and p99 under 2500 ms. |
| raw payload load time | `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` and parsed payload views return permitted payload detail with p95 under 1200 ms and p99 under 3000 ms for approved payload sizes. |
| partner health load time | `GET /api/loadboard/loads/tenders/partners/health` returns partner health summaries with p95 under 900 ms and p99 under 2000 ms. |
| response retry time | `POST /api/loadboard/loads/tenders/:tender_id/retry-response` returns accepted, blocked, retryable, or failed state with p95 under 1500 ms and p99 under 3500 ms when the partner transport is healthy. |
| export generation time | `GET /api/loadboard/loads/tenders/export` starts response streaming with p95 under 2000 ms and completes within the configured export timeout for permitted export sizes. |

## Tested Volume Targets

Production readiness requires evidence at or above these tested limits:

| Volume | Minimum tested target |
| --- | --- |
| maximum tender volume | 100,000 company-scoped tender rows with at least 25,000 active EDI tenders. |
| payload size | Raw payload and parsed payload paths tested with 1 MB typical payloads and 5 MB maximum accepted payloads. |
| event history size | Detail and event routes tested with 250 events per tender and mixed system, operator, response, replay, and load-creation events. |
| dead-letter backlog | Dead-letter views, retry paths, and monitoring evidence tested with 500 open dead-letter records and 5,000 historical records. |

## Load Test Scenarios

Add load tests for common tender views and high-volume payload histories:

- Open `/edi`, hydrate session, and load the default tender queue through `GET /api/loadboard/loads/tenders`.
- Apply common saved views for new tenders, needs pricing, needs capacity, failed responses, validation failures, duplicate conflicts, due soon, and partner-specific queues.
- Run broad search and highly selective filters against high-volume company-scoped tender rows.
- Open tender detail, event history, raw payload, parsed payload, response history, and related load sections for high-volume payload histories.
- Exercise permitted accept, reject, hold, pricing review, capacity review, duplicate resolution, validation resolution, and response retry mutations with CSRF, idempotency, and concurrency fields.
- Run export for permitted filtered result sets and verify streaming start time, row cap behavior, restricted-field exclusion, and audit evidence.
- Verify partner health under healthy, degraded, and unavailable partner states.

## Evidence Requirements

Every performance run must record p50, p95, p99, max latency, error rate, timeout count, request count, concurrency, row count, payload size, event count, dead-letter backlog, export row count where relevant, database CPU and memory, Code Engine CPU and memory, bottleneck notes, remediation owner, test date, tested git commit, tested image, tested database, and release decision.

## Production Readiness Gate

Block production readiness when performance targets are not met.

Release is blocked when any v1 route exceeds the p95 or p99 target without a documented remediation owner and approved temporary operating limit. Release is also blocked when load tests use demo tenders, placeholder payloads, fake partner records, unscoped company data, unbounded exports, or browser-only placeholder rows.

Performance approval must confirm that `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`, `GET /api/loadboard/loads/tenders/partners/health`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, and `POST /api/loadboard/loads/tenders/:tender_id/retry-response` meet their targets before production signoff.
