# Reporting CSV And XLSX Usability

Task 34 standardizes spreadsheet exports for finance reporting.

## Routes

- Browser: `/reporting`
- API: `GET /api/finance/reports/runs/:run_id/export?format=csv`
- API: `GET /api/finance/reports/runs/:run_id/export?format=xlsx`
- API: `GET /api/finance/reports/exports/:export_id/download?format=xlsx`

## CSV Contract

- CSV remains UTF-8 with `Content-Type: text/csv; charset=utf-8`.
- Metadata rows include run id, report key, redaction state, and redacted fields.
- Column order is stable: label, load count, document count, audit events, revenue, cost, margin, margin percent, and redaction.
- Formula-leading cells are prefixed to prevent spreadsheet execution.
- Empty exports retain headers and metadata.

## XLSX Contract

- XLSX exports return `Content-Type: application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`.
- Output is a valid `.xlsx` ZIP/OpenXML workbook, not renamed CSV.
- Workbook sheets are stable:
  - `Report`: rows, totals, and redaction state.
  - `Metadata`: report title, report key, run id, date range, generated timestamp, redaction state, and filter summary.
- Restricted callers receive the same redacted snapshot and filter redaction policy used by CSV/PDF.

## UI

The `/reporting` export preview includes a Spreadsheet QA panel showing CSV and XLSX usability expectations before download.

## Targeted Evidence

- `scripts/reporting-task34-csv-xlsx-usability-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_34_csv_xlsx_usability`
