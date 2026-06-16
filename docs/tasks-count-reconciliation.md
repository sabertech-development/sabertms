# Tasks count reconciliation

Tasks count reconciliation defines how the Tasks workspace keeps sidebar badges, queue cards, table totals, Dashboard counts, Command Center counts, and API totals aligned for the same authenticated company and filter scope.

STLoads remains the loadboard of record. Count reconciliation reads Saber TMS task rows and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route

- `GET /api/tasks/count-reconciliation`
- Optional filters: `queue`, `priority`
- Read dependencies: authenticated Saber session, company scope, Tasks read permission, Tasks read rate-limit bucket, and the `tasks` table.

The route returns the task-owned canonical count, count source rows, reconciliation checks, a count refresh route, and a state of `matching` or `degraded`.

## Required count sources

- sidebar badges
- queue cards
- table totals
- Dashboard counts
- Command Center counts
- API totals

The task-owned API total from `GET /api/tasks/count-reconciliation` is the source of record when any display count is stale or temporarily inconsistent.

## Required checks

- matching counts: all visible count surfaces match the canonical task-owned count for the same company and scope.
- filtered counts: queue, owner, priority, status, due, SLA, escalation, and archive filters are preserved before comparing counts.
- stale counts: stale values show a degraded-state warning instead of silently showing conflicting totals.
- cross-module counts: Dashboard and Command Center task counts reconcile against the same task-owned scope.
- tenant isolation: counts are scoped by `tasks.company_name = authenticated company` and never include cross-company rows.
- count refresh behavior: refresh updates counts without clearing filters, selected task, inspector state, or usable rows.

## Degraded-state warning

When counts disagree, the UI must show a plain-English degraded-state warning:

`Task counts are temporarily inconsistent. Use task-owned API totals as the source of record and refresh counts.`

Do not hide mismatches, pick the largest count silently, expose SQL, expose stack traces, or show raw provider payloads. Operators can keep working from task-owned rows while counts refresh.

## Release evidence

Before production signoff, attach evidence for:

- matching counts
- filtered counts
- stale counts
- cross-module counts
- tenant isolation
- count refresh behavior
- `task_count_mismatch` observability
- route documentation in `apiroutes.md`

Run `npm run test:tasks:counts` before release signoff. Expected output is `Tasks count reconciliation validation passed.`
