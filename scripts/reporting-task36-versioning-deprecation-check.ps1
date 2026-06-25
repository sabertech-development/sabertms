$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      '"/:report_key/versions", get(get_finance_report_versions)',
      "get_finance_report_versions",
      "report_version_history_json",
      "report_versioning_policy_json",
      "current_version",
      "replacement_report",
      "migration_notes",
      "compatibility_window",
      "deprecation_warning",
      "retirement_state",
      "breaking_change_control"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "GET /api/finance/reports/:report_key/versions",
      "finance_report_versions_read"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "version_metadata",
      "reporting_versions_route",
      "Version",
      "Retirement",
      "Replacement",
      "Migration",
      "Compatibility",
      "Version control"
    )
  },
  @{
    Path = "docs/reporting-versioning-deprecation.md"
    Patterns = @(
      "GET /api/finance/reports/:report_key/versions",
      "version_metadata",
      "historical run behavior",
      "reporting_task_36_versioning_deprecation"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_36_versioning_deprecation",
      "GET /api/finance/reports/:report_key/versions",
      "version_metadata",
      "Historical run behavior"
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
if ($tracker -match "Task 36 - Add Governed Report Versioning And Deprecation") {
  throw "Task 36 still present in reporting.md"
}
if ($tracker -notmatch "Task 37 - Add Credit Memo Workflow Coverage") {
  throw "Task 37 should remain in reporting.md"
}

Write-Host "Reporting Task 36 versioning and deprecation targeted checks passed."
