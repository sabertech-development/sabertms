# Finance Reporting Role Matrix

Finance Reporting uses route-owned permissions and company scope for every `/reporting` API workflow. Broad non-finance roles do not grant restricted financial visibility.

## Roles

| Role | Permissions | Browser actions | API routes |
| --- | --- | --- | --- |
| `reporting_read` | `finance.reporting.read` | View catalog, run history, run detail | `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `GET /api/finance/reports/runs/:run_id` |
| `reporting_runner` | `finance.reporting.read`, `finance.reporting.run` | View catalog, run history, run reports | `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id` |
| `reporting_exporter` | `finance.reporting.read`, `finance.reporting.run`, `finance.reporting.export` | Run reports and export unexpired CSV runs | `GET /api/finance/reports`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id`, `GET /api/finance/reports/runs/:run_id/export` |
| `reporting_restricted_finance` | `finance.reporting.read`, `finance.reporting.run`, `finance.reporting.export`, `finance.reporting.restricted` | View, run, and export restricted finance values | All Reporting v1 routes |
| `reporting_admin` | `finance.reporting.read`, `finance.reporting.run`, `finance.reporting.export`, `finance.reporting.restricted`, `finance.reporting.admin` | Own retention policy, governance evidence, and release review | All Reporting v1 routes; no retention mutation route is exposed in v1 |
| `reporting_audit_reviewer` | `finance.reporting.read`, `finance.reporting.audit_review` | Review audit evidence and legal-hold state without restricted values | `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `GET /api/finance/reports/runs/:run_id` |

## Restricted Fields

Restricted finance visibility is limited to sessions with `finance.reporting.restricted`. The redacted field set includes `revenue_amount`, `cost_amount`, `margin_amount`, `margin_percent`, `fuel_amount`, `ifta_tax_due`, and sensitive `filters`.

## Governance Rules

- Reporting run retention class is `finance_report_run_7y`.
- Default retention is 2555 days.
- Legal-hold runs are not purge eligible.
- Runs are not purge eligible while `purge_eligible_after` is in the future.
- Expired runs are not exportable unless a future explicit policy says otherwise.
- Reporting v1 exposes no purge, retention override, legal-hold placement, or legal-hold release mutation route.
- Reserved audit operations are `finance_report_purge_evaluated`, `finance_report_purge_denied`, `finance_report_retention_override`, `finance_report_legal_hold_placed`, and `finance_report_legal_hold_released`.
