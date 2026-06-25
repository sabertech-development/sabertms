# Reporting Accounting Data Quality Queue Coverage

Task 52 adds reporting visibility for the accounting data quality queue.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/data-quality`

## Accounting Contract

The data quality contract covers missing customer terms, missing billing contact, invalid invoice address, missing documents, mismatched totals, duplicate candidates, failed sync, stale invoices, and closed-period conflicts.

## Reporting Visibility

The reporting catalog includes `accounting_data_quality_workflow`. Reports include issue owner, severity, age, safe next action, affected record route, and redaction state.

## Diagnostic Safety

Data quality reports are actionable and do not expose raw diagnostics. Support-only details, provider payloads, raw sync errors, internal notes, and database details are redacted.

## Targeted Evidence

- `scripts/reporting-task52-accounting-data-quality-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_52_accounting_data_quality`
