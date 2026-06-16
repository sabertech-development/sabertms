# Tasks performance targets

Tasks performance targets define the maximum acceptable latency, enforced production targets, tested data volumes, load test scenarios, evidence requirements, and production readiness blockers for the `/tasks` workspace and task API routes. STLoads remains the loadboard of record; these targets govern Saber TMS task workflow reads and mutations only and do not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

Missing evidence, unexplained latency regression, elevated error rate, cross-company leakage, unbounded export behavior, browser layout instability, or Code Engine resource pressure is a release blocker.

## Route coverage

Performance evidence must cover these browser workflows and backend routes:

- `/tasks`
- `/tasks?selected_id={task_id}&inspector=open`
- `/tasks?status={status}&priority={priority}&owner={owner}&queue={queue}`
- `/tasks?sort={field}_{direction}`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/tasks/calendar`
- `GET /api/tasks/service-level-widgets`
- `GET /api/tasks/performance-targets`
- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `POST /api/tasks/bulk/review`
- `GET /api/dashboard/export?section=tasks`

Mutation routes are tested in staging with bounded records, idempotency checks where applicable, permission checks, tenant isolation, audit verification, and no external STLoads mutation.

`GET /api/tasks/performance-targets` exposes the current task performance contract to authenticated, company-scoped users with Tasks read permission. The route is read-only, rate-limited, and returns `tasks.performance.v1` targets, safeguards, observability metrics, query limits, payload caps, pagination requirements, query plan requirements, timeout behavior, and index evidence.

## Enforced production targets

| Workflow | Route | p95 target | p99 target | Enforcement |
| --- | --- | --- | --- | --- |
| queue load | `GET /api/tasks` | 750 ms | 1500 ms | `limit` is capped at 100, `cursor` is capped at 5000, stable `updated_at desc, id desc` pagination is required, and `tasks_perf_company_updated_idx` backs large queues. |
| search | `GET /api/tasks` | 900 ms | 2000 ms | Free-text search keeps company scope, uses bounded pagination, and requires query plans that use trigram/search plus company/update indexes. |
| filter apply | `GET /api/tasks` | 900 ms | 2000 ms | Status, priority, owner, queue, due, type, source, related, SLA, escalation, blocker, watcher, and archive filters remain bounded and company-scoped. |
| inspector load | `GET /api/tasks/:id`, comments, activity, links, SLA, attachments metadata | 1000 ms | 2500 ms | Single-task hydration is company-scoped and must use task id lookup plus bounded related collections. |
| bulk preview | `POST /api/tasks/bulk/review` | 1000 ms | 2500 ms | Preview accepts at most 500 task ids and the payload cap is 1 MiB; oversized requests fail before any database query. |
| bulk apply | dashboard task bulk apply route | 1500 ms | 3000 ms | Confirmed execution must reuse the bounded preview contract, idempotency, permission gates, audit evidence, and per-record failure handling. |
| export generation | `GET /api/dashboard/export?section=tasks` | 2000 ms start | 5000 ms p99 start | Exports are capped at 10,000 task rows, permissioned, redacted, audited, and timeout-bound. |
| saved view load | `GET /api/tasks/saved-views` | 500 ms | 1200 ms | Saved views are company/role scoped, bounded to 100 rows, and backed by `task_saved_views_perf_company_role_idx`. |
| calendar load | `GET /api/tasks/calendar` | 1000 ms | 2500 ms | Calendar windows are bounded, response entries are capped at 500, and due date plus handoff evidence indexes are required. |

Large companies must keep route latency, pagination stability, export limits, query plans, and timeout evidence current before release signoff. Query plans must show company-scoped index use for queue load, search, filter apply, inspector load, bulk preview, bulk apply, export generation, saved view load, and calendar load.

## Maximum acceptable latency

| Workflow | Target |
| --- | --- |
| list load time | `GET /api/tasks` returns the first usable page with p95 under 750 ms and p99 under 1500 ms at limit 50 for the operating company profile. |
| filter response time | Status, priority, owner, queue, due, type, related entity, SLA, escalation, and saved-view filters return p95 under 900 ms and p99 under 2000 ms. |
| sort response time | Updated, due date, priority, status, owner, queue, type, and stable id tie-breaker sorts return p95 under 900 ms and p99 under 2000 ms. |
| mutation latency | `POST /api/tasks`, `PATCH /api/tasks/:id`, comment creation, assignment, status, priority, due date, escalation, archive, and bulk compatibility mutations return p95 under 1000 ms and p99 under 2500 ms when dependencies are healthy. |
| inspector hydration time | Task detail, comments, activity, assignment history, links, SLA, attachments metadata, calendar links, and related record summaries hydrate the inspector with p95 under 1000 ms and p99 under 2500 ms. |
| export generation time | `GET /api/dashboard/export?section=tasks` starts the response with p95 under 2000 ms and completes within the configured export timeout for permitted export sizes. |

Browser rendering for `/tasks` must keep the dense table, command bar, filters, inspector drawer, calendar mode, bulk review panel, and sticky horizontal table stable without row-height jumps or overlapping controls. Performance remediation must not weaken the visual contract, remove route-owned empty states, or introduce placeholder task rows.

## Maximum tested task volume

Small company:

- 1,000 open tasks
- 10,000 historical tasks
- 5,000 comments
- 2,500 activity or audit rows
- 500 recurring task schedules

Operating company:

- 25,000 open tasks
- 250,000 historical tasks
- 100,000 comments
- 250,000 activity or audit rows
- 5,000 recurring task schedules

Large company:

- 100,000 open tasks
- 1,000,000 historical tasks
- 500,000 comments
- 1,000,000 activity or audit rows
- 25,000 recurring task schedules

Stress profile:

- 250,000 open tasks
- 2,500,000 historical tasks
- 1,000,000 comments
- 2,500,000 activity or audit rows
- 50,000 recurring task schedules

The stress profile is a planning ceiling, not normal production readiness. If a tenant approaches the stress profile, query plans, pagination depth, archival strategy, export caps, indexes, database CPU and memory, and Code Engine CPU and memory must be reviewed before release signoff.

## Load test scenarios

Load tests must cover common task views and high-volume queues:

- My open tasks saved view.
- Unassigned queue.
- Overdue and due-soon queues.
- High and critical priority queues.
- STLoads sync issue queue.
- Supervisor review and escalation queue.
- Accounting and compliance queues with permissioned fields.
- Calendar view for due dates, recurrence, escalations, and handoffs.
- Search with valid task id, related entity, source reference, owner, queue, and free-text terms.
- Status, priority, owner, queue, due, type, related, SLA, escalation, archive scope, and saved-view filters.
- Sort by updated time, due time, priority, status, owner, queue, type, and stable id.
- Inspector hydration for detail, comments, activity, links, SLA, assignment history, and attachments metadata.
- Create, update, assign, reassign, complete, cancel, reopen, comment, escalate, archive, and bulk review command paths.
- Export with filters, selected ids, redaction, permission denial, cap enforcement, and audit failure.
- Tenant isolation with overlapping task ids, related load ids, owner names, queue names, source references, and STLoads-origin issue references.

Load tests must run against seeded company-scoped data, not demo rows or browser placeholders. Every scenario must record p50, p95, p99, max latency, error rate, timeout count, request count, concurrency, row count, export row count where relevant, database CPU and memory, Code Engine CPU and memory, bottleneck notes, remediation owner, and release decision.

## Production readiness gate

Block production readiness when performance targets are not met.

Tasks release readiness is blocked until:

- small company, operating company, and large company profiles have current performance evidence
- list load time, filter response time, sort response time, mutation latency, inspector hydration time, and export generation time meet the targets above or have a named remediation owner and explicit engineering, operations, and business acceptance
- read route error rate remains under 1 percent
- mutation route error rate remains under 2 percent
- exports remain capped, audited, permissioned, and redacted
- tenant isolation passes under load
- no broad query removes company scope
- no UI remediation violates the dense enterprise Tasks visual contract
- no placeholder rows or demo values are introduced
- route documentation in `apiroutes.md` is current
- `GET /api/tasks/performance-targets` reflects the active p95/p99 targets, caps, pagination requirements, payload caps, query-plan requirements, timeout behavior, and index evidence
- `backend/migrations/0377_task_performance_indexes.sql` is applied or otherwise covered by equivalent production indexes
- query-plan evidence in `docs/tasks-query-plans.md` is reviewed for slow routes
- monitoring thresholds in `docs/tasks-monitoring-alerts.md` are aligned to observed latency

Failure of any gate item blocks production release until resolved or explicitly accepted by engineering, operations, and business owners.
