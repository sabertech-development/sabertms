# Reporting Revenue Recognition And Accrual Boundary Coverage

Task 42 adds reporting visibility for revenue recognition and accrual boundary policy.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/revenue-recognition-policy`

## Accounting Contract

The revenue recognition policy contract exposes invoice date, service date, ship date, delivery date, closeout date, accounting period, recognition rules, period assignment fields, and accrual boundary states.

## Reporting Visibility

The reporting catalog includes `revenue_recognition_workflow`. Run snapshots preserve date basis, period policy, accrual boundary state, period assignment, historical policy version, and closed-period status for AR, revenue, invoice, and closeout reports.

## Historical Reruns

Historical reruns preserve the original period context and policy version. Closed-period behavior blocks silent period reassignment and keeps rerun output consistent with the period policy used at the time.

## Targeted Evidence

- `scripts/reporting-task42-revenue-recognition-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_42_revenue_recognition`
