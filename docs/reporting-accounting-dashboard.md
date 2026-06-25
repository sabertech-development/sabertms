# Reporting Accounting Dashboard Coverage

Task 51 adds reporting visibility for accounting dashboard metrics.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/dashboard`

## Accounting Contract

The accounting dashboard contract covers AR summary, aging totals, overdue trend, dispute exposure, cash applied today, billing blockers, sync failures, collections queue, and high-risk exports.

## Reporting Visibility

The reporting catalog includes `accounting_dashboard_workflow`. Dashboard numbers reconcile to route-backed accounting reports and expose source report, reconciliation state, drilldown route, and permission state.

## Drilldowns

Permitted drilldowns route to underlying invoices, payments, disputes, sync failures, and collections. Forbidden drilldowns fail closed and restricted financial values remain redacted.

## Targeted Evidence

- `scripts/reporting-task51-accounting-dashboard-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_51_accounting_dashboard`
