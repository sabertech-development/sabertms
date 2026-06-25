# Reporting Reconciliation Workspace Coverage

Task 54 adds reporting visibility for the accounting reconciliation workspace.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/sync/reconciliation`

## Accounting Contract

The sync reconciliation contract compares TMS invoice/payment data to external accounting system records and identifies missing external IDs, stale sync, failed sync, duplicate external records, amount variance, and status variance.

## Reporting Visibility

The reporting catalog includes `accounting_reconciliation_workflow`. Reconciliation reports expose mismatch state, retry/reconcile action availability, permission state, audit state, and redaction state.

## Safety

Reconciliation reports are support-safe, permissioned, and audit-backed. Provider payloads and raw external accounting responses remain redacted.

## Targeted Evidence

- `scripts/reporting-task54-accounting-reconciliation-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_54_accounting_reconciliation`
