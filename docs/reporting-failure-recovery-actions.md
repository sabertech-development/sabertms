# Reporting Failure Recovery Actions

Task 31 adds operator-safe recovery for failed finance report runs on `/reporting`.

## Routes

- Browser: `/reporting`
- API: `POST /api/finance/reports/runs/:run_id/retry`
- API: `POST /api/finance/reports/runs/:run_id/rerun`
- API: `GET /api/finance/reports/runs/:run_id/error-summary`

## Controls

- `Retry` creates a new run from a failed, timed-out, or cancelled source run and requires `x-sabertms-csrf: finance.v1` plus `idempotency-key`.
- `Rerun With Same Filters` creates a new run from the selected source run and now also requires `idempotency-key`.
- `Edit Filters` loads the selected run's report key, dates, and optional JSON filters back into the filter panel.
- `Contact Support` and `Copy Support ID` expose only a generated support ID.
- `Download Safe Error Summary` returns redacted JSON for failed runs without SQL, stack traces, provider payloads, credentials, tokens, cookies, or restricted finance values.

## Backend Guarantees

- Retry and rerun are company scoped, permissioned with `finance.reporting.run`, CSRF protected, and idempotent.
- Retry is allowed only when the source run is failed, timed out, or cancelled.
- Safe error summary reads require `finance.reporting.read` and respect restricted-report access checks.
- Support IDs are derived from run identity and correlation state, allowing audit correlation without exposing internals.
- Audit operations are `finance_report_retry`, `finance_report_rerun`, and `finance_report_error_summary_read`.

## Targeted Evidence

- `scripts/reporting-task31-failure-recovery-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_31_failure_recovery`
