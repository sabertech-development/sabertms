$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/gl-mapping", get(get_gl_mapping)',
      "finance_invoice_gl_mapping_contract_context",
      "finance_accounting_gl_mapping_forbidden",
      "gl_account",
      "cost_center",
      "export_reconciliation"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "gl_mapping_workflow",
      "GL Coding And Account Mapping",
      "GET /api/finance/accounting/gl-mapping",
      "reconciles_to_exported_accounting_data",
      "invoice_line_items",
      "write_offs"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_gl_mapping"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "gl_mapping_workflow",
      "Credit Memos",
      "Line Items",
      "Sync"
    )
  },
  @{
    Path = "docs/reporting-gl-mapping.md"
    Patterns = @(
      "GET /api/finance/accounting/gl-mapping",
      "GL account, department, cost center",
      "reconciles mapped and unmapped",
      "reporting_task_43_gl_mapping"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_43_gl_mapping",
      "GET /api/finance/accounting/gl-mapping",
      "GL account",
      "reconcile to exported accounting data"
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
if ($tracker -match "Task 43 - Add GL Coding And Account Mapping Coverage") {
  throw "Task 43 still present in reporting.md"
}
if ($tracker -notmatch "Task 44 - Add Invoice Numbering Policy Coverage") {
  throw "Task 44 should remain in reporting.md"
}

Write-Host "Reporting Task 43 GL mapping targeted checks passed."
