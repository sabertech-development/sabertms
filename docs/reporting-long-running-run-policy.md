# Reporting Long-Running Run Policy

The `/reporting` workspace shows safe progress states for expensive report runs without exposing SQL, stack traces, query plans, worker internals, provider payloads, or raw execution diagnostics.

## States

| State | Operator meaning | Safe UI behavior |
| --- | --- | --- |
| `queued` | The run is accepted and waiting for reporting execution. | Show queued progress, allow refresh/poll, and allow cancel where policy allows. |
| `running` | The run is executing. | Show safe progress copy and a polling interval only. Do not block the browser thread. |
| `canceling` | A cancellation request is in progress. | Disable duplicate cancel attempts and continue polling the run detail route. |
| `cancelled` / `canceled` | The run was canceled before delivery. | Disable export, preserve audit, and allow rerun where permission allows. |
| `timed_out` | The run exceeded the safe execution window. | Show timeout copy and allow rerun with narrower filters. |
| `failed` | The run failed safely. | Show stable failure code/copy only and allow rerun. |
| `completed` / `complete` | The run completed. | Enable review/export according to export permission and redaction state. |

## Routes

- `GET /api/finance/reports/runs/:run_id` returns run status, safe progress metadata, lifecycle metadata, cancellation availability, and redacted failure details.
- `POST /api/finance/reports/runs/:run_id/cancel` requires finance CSRF, reporting run permission, company scope, restricted-report permission where needed, audit, and a company-scoped run predicate.
- `POST /api/finance/reports/runs/:run_id/rerun` reuses the existing permission, CSRF, company scope, redaction, and audit policy.

## Audit And Redaction

Cancel and rerun behavior is audit-backed through `finance_report_cancel` and `finance_report_rerun`. Progress details are deliberately business-safe: they include state, percent, detail, and poll interval, but never SQL, stack traces, database identifiers, provider payloads, raw exception messages, or cross-company data.
