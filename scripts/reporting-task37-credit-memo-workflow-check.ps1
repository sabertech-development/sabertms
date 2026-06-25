$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/credit-memos", get(get_accounting_credit_memos).post(post_accounting_credit_memo)',
      '"/credit-memos/:credit_memo_id/approve", post(post_credit_memo_approve)',
      '"/credit-memos/:credit_memo_id/apply", post(post_credit_memo_apply)',
      '"/credit-memos/:credit_memo_id/void", post(post_credit_memo_void)',
      '"/credit-memos/:credit_memo_id/audit", get(get_credit_memo_audit_contract)',
      "finance_invoice_credit_memo_contract_context",
      "finance_accounting_credit_memo_guarded",
      "finance_accounting_credit_memo_apply_guarded",
      "finance_accounting_credit_memo_approval_required",
      "finance_accounting_credit_memo_void_guarded",
      "finance_accounting_period_closed"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "credit_memo_workflow",
      "Credit Memo Workflow",
      "workflow_coverage",
      "report_workflow_coverage_json",
      "GET /api/finance/accounting/credit-memos",
      "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_credit_memos"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "credit_memo_workflow",
      "AR Aging",
      "Payments",
      "Disputes",
      "Statements"
    )
  },
  @{
    Path = "docs/reporting-credit-memo-workflow.md"
    Patterns = @(
      "GET /api/finance/accounting/credit-memos",
      "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply",
      "workflow_coverage",
      "reporting_task_37_credit_memo_workflow"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_37_credit_memo_workflow",
      "GET /api/finance/accounting/credit-memos",
      "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply",
      "workflow_coverage"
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
if ($tracker -match "Task 37 - Add Credit Memo Workflow Coverage") {
  throw "Task 37 still present in reporting.md"
}
if ($tracker -notmatch "Task 38 - Add Customer Statement Workflow Coverage") {
  throw "Task 38 should remain in reporting.md"
}

Write-Host "Reporting Task 37 credit memo workflow targeted checks passed."
