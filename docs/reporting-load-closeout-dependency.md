# Reporting Load Closeout Dependency Coverage

Task 53 adds reporting visibility for the dependency between load closeout and invoice readiness.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/loads/:load_id/billing-readiness`

## Accounting Contract

The billing-readiness contract now includes closeout state, blockers, required documents, rating snapshot, accounting period, and safe next action.

## Reporting Visibility

The reporting catalog includes `load_closeout_dependency_workflow`. Reports block or flag records that treat non-closeout-ready loads as invoice-ready.

## Policy Alignment

Invoice readiness reporting aligns with load closeout policy. Non-closeout-ready loads are not invoice-ready, and readiness reports surface the required evidence before billing can proceed.

## Targeted Evidence

- `scripts/reporting-task53-load-closeout-dependency-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_53_load_closeout_dependency`
