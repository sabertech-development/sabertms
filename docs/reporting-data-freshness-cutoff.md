# Reporting Data Freshness And Cutoff Handling

Task 32 adds finance reporting freshness and accounting cutoff evidence to `/reporting`.

## Routes

- Browser: `/reporting`
- API: `POST /api/finance/reports/:report_key/run`
- API: `GET /api/finance/reports/runs/:run_id`

## Freshness Contract

Every new report snapshot stores immutable freshness context:

- `accounting_cutoff`: the last closed accounting date, currently the final day of the prior month.
- `timezone`: the reporting timezone used for cutoff display.
- `as_of_timestamp`: when the report snapshot was generated.
- `source_refresh_timestamp`: the source refresh boundary represented by the snapshot.
- `closed_period_status`: `closed_period`, `open_period`, or `crosses_closed_period_boundary`.
- `period_lock_rules`: closed-period lock and future-source blocking policy.
- `incomplete_source_boundary`: whether the request crosses into source data that is not ready.

## Enforcement

- `POST /api/finance/reports/:report_key/run` rejects date ranges with `date_to` after the current reporting date using stable error `finance_report_incomplete_source_boundary`.
- Runs that cross closed and open accounting periods are allowed but return warning context in `freshness.warnings`.
- `GET /api/finance/reports/runs/:run_id` returns the stored freshness context from the historical run snapshot so later source refreshes do not rewrite prior evidence.

## UI

The `/reporting` run inspector includes a Data Freshness panel with accounting cutoff, timezone, as-of timestamp, source refresh timestamp, closed-period status, and period lock rules.

## Targeted Evidence

- `scripts/reporting-task32-data-freshness-cutoff-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_32_data_freshness_cutoff`
