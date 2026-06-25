$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      'const REPORT_EXPORT_FORMATS: &[&str] = &["csv", "pdf"];',
      '"pdf" => Some("application/pdf")',
      '"pdf" => Some("pdf")',
      'pdf_export_body',
      '%PDF-1.4',
      'SABER TMS',
      'Footer: Saber TMS finance report export | Page 1 of 1',
      'result_snapshot_for_access',
      'pdf_escape',
      'reporting_filters_summary_for_export'
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      'Print/PDF QA',
      'reporting-print-pdf-panel',
      'Header',
      'Footer',
      'Totals',
      'Redaction'
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      'export_formats: &["csv", "pdf"]'
    )
  },
  @{
    Path = "docs/reporting-print-pdf-layout-qa.md"
    Patterns = @(
      '%PDF-1.4',
      'GET /api/finance/reports/exports/:export_id/download?format=pdf',
      'redacted filters',
      'reporting_task_33_print_pdf_layout'
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      'reporting_task_33_print_pdf_layout',
      'GET /api/finance/reports/exports/:export_id/download?format=pdf',
      'Content-Type: application/pdf',
      '%PDF-1.4'
    )
  }
)

foreach ($check in $checks) {
  if (!(Test-Path $check.Path)) {
    throw "Missing expected file $($check.Path)"
  }
  $content = Get-Content $check.Path -Raw
  foreach ($pattern in $check.Patterns) {
    if ($content -notmatch [regex]::Escape($pattern)) {
      throw "Missing pattern '$pattern' in $($check.Path)"
    }
  }
}

$tracker = Get-Content "reporting.md" -Raw
if ($tracker -match "Task 33 - Add Print And PDF Layout QA") {
  throw "Task 33 still present in reporting.md"
}
if ($tracker -notmatch "Task 34 - Improve CSV And XLSX Usability") {
  throw "Task 34 should remain in reporting.md"
}

Write-Host "Reporting Task 33 print and PDF layout targeted checks passed."
