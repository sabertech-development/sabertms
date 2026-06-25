# Reporting Print And PDF Layout QA

Task 33 adds print/PDF layout evidence for finance reporting exports.

## Routes

- Browser: `/reporting`
- API: `GET /api/finance/reports/runs/:run_id/export?format=pdf`
- API: `GET /api/finance/reports/exports/:export_id/download?format=pdf`

## PDF Contract

PDF exports are generated as valid `%PDF-1.4` documents with:

- Saber TMS branding.
- Report title, report key, run id, date range, generated timestamp, actor/company audit reference, filter summary, redaction state, and redacted field list.
- Table header, row data, totals, footer, and page number.
- Safe escaping for PDF text content.
- Redaction through the same `result_snapshot_for_access` path used by CSV exports.

## Print QA

The `/reporting` inspector includes a Print/PDF QA panel before export actions. It identifies header, footer, totals, and redaction behavior so operators can confirm the print layout contract before downloading.

## Redaction

PDF exports must not include restricted finance values for callers without `finance.reporting.restricted`. Filters are summarized as `[redacted filters]` for restricted callers, and restricted report access remains blocked before export.

## Targeted Evidence

- `scripts/reporting-task33-print-pdf-layout-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_33_print_pdf_layout`
