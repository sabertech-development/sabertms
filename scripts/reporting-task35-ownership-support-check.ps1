$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "support_metadata",
      "report_support_metadata_json",
      "owner",
      "steward",
      "approver",
      "sla",
      "support_contact",
      "escalation_path",
      "deprecation_policy",
      "internal_support_notes",
      "[restricted]"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "support_metadata",
      "Owner",
      "Steward",
      "Approver",
      "SLA",
      "Support",
      "Escalation",
      "Deprecation",
      "support_contact"
    )
  },
  @{
    Path = "docs/reporting-ownership-support-metadata.md"
    Patterns = @(
      "GET /api/finance/reports/catalog",
      "support_metadata",
      "internal_support_notes",
      "[restricted]",
      "reporting_task_35_ownership_support_metadata"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_35_ownership_support_metadata",
      "GET /api/finance/reports/catalog",
      "support_metadata",
      "internal_support_notes"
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
if ($tracker -match "Task 35 - Add Report Ownership And Support Metadata") {
  throw "Task 35 still present in reporting.md"
}
if ($tracker -notmatch "Task 36 - Add Governed Report Versioning And Deprecation") {
  throw "Task 36 should remain in reporting.md"
}

Write-Host "Reporting Task 35 ownership and support metadata targeted checks passed."
