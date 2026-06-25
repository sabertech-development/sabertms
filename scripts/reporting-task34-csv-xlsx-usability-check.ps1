$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      'const REPORT_EXPORT_FORMATS: &[&str] = &["csv", "xlsx", "pdf"];',
      '"xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")',
      '"xlsx" => Some("xlsx")',
      'xlsx_export_body',
      'xlsx_sheet_xml',
      'zip_store_files',
      'crc32',
      'Report',
      'Metadata',
      'formula_safe_csv_value'
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      'Spreadsheet QA',
      'reporting-spreadsheet-qa-panel',
      'Stable headers, UTF-8, formula-safe cells',
      'Workbook with Report and Metadata sheets'
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      'export_formats: &["csv", "xlsx", "pdf"]'
    )
  },
  @{
    Path = "docs/reporting-csv-xlsx-usability.md"
    Patterns = @(
      'GET /api/finance/reports/exports/:export_id/download?format=xlsx',
      'valid `.xlsx` ZIP/OpenXML workbook',
      'formula-leading cells',
      'reporting_task_34_csv_xlsx_usability'
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      'reporting_task_34_csv_xlsx_usability',
      'GET /api/finance/reports/exports/:export_id/download?format=xlsx',
      'Content-Type: application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
      'valid ZIP/OpenXML workbook'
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
if ($tracker -match "Task 34 - Improve CSV And XLSX Usability") {
  throw "Task 34 still present in reporting.md"
}
if ($tracker -notmatch "Task 35 - Add Report Ownership And Support Metadata") {
  throw "Task 35 should remain in reporting.md"
}

Write-Host "Reporting Task 34 CSV and XLSX usability targeted checks passed."
