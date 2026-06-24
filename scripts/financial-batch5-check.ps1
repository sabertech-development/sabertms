$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$frontend = Join-Path $root "frontend/src/pages/accounting.rs"
$backend = Join-Path $root "backend/src/api/finance_accounting.rs"
$docs = Join-Path $root "docs/finance-scope-freeze.md"
$routes = Join-Path $root "apiroutes.md"
$plan = Join-Path $root "financial.md"

function Require-Needle {
    param(
        [string] $Path,
        [string] $Needle
    )

    $content = Get-Content -Raw -Path $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing '$Needle' in $Path"
    }
}

$frontendNeedles = @(
    "ACCOUNTING_RECEIVABLES_READINESS",
    "Unpaid",
    "Partially paid",
    "Paid",
    "Overdue",
    "Aging buckets",
    "Disputed",
    "Adjusted",
    "Unreconciled",
    "Payment summary",
    "Reconciliation state",
    "Blockers",
    "Evidence links",
    "payment notes redacted",
    "bank references redacted",
    "settlement identifiers redacted",
    "tax identifiers redacted"
)

$backendNeedles = @(
    "ACCOUNTING_RECEIVABLES_STATES",
    "ACCOUNTING_AGING_BUCKETS",
    "ACCOUNTING_RECONCILIATION_GUARDS",
    "finance_invoice_receivables_contract_context",
    "receivables_contract",
    "unpaid",
    "partially paid",
    "paid",
    "overdue",
    "disputed",
    "adjusted",
    "unreconciled",
    "duplicate payment prevention",
    "overpayment handling",
    "invoice payment state drift prevention",
    "payment_mutation_route_supported",
    "finance_payment_duplicate",
    "finance_payment_overpayment",
    "finance_payment_currency_mismatch",
    "finance_reconciliation_failed"
)

$docNeedles = @(
    "Accounting Batch 5 - Receivables, Payments, Aging, And Reconciliation Readiness",
    "unpaid, partially paid, paid, overdue, disputed, adjusted, and unreconciled",
    "current, 1-30, 31-60, 61-90, and 90+",
    "company-scoped data",
    "amount sign validation",
    "due date logic",
    "partial payment logic",
    "duplicate payment prevention",
    "overpayment handling",
    "invoice payment state drift prevention",
    "payment notes, bank references, settlement identifiers, tax identifiers, and restricted financial values",
    "finance_payment_duplicate",
    "finance_payment_overpayment",
    "finance_reconciliation_failed"
)

$routeNeedles = @(
    "Accounting Batch 5 receivables, payments, aging, and reconciliation readiness",
    "GET /api/finance/accounting",
    "GET /api/finance/accounting/:accounting_id",
    "receivables_contract",
    "payment_mutation_route_supported=false",
    "finance_payment_route_unsupported",
    "finance_payment_duplicate",
    "finance_payment_overpayment",
    "finance_reconciliation_failed",
    "No payment or reconciliation mutation route is added"
)

foreach ($needle in $frontendNeedles) { Require-Needle -Path $frontend -Needle $needle }
foreach ($needle in $backendNeedles) { Require-Needle -Path $backend -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 5 - Receivables, Payments, Aging, And Reconciliation Readiness")) {
    throw "Accounting Batch 5 still exists in financial.md"
}

Write-Host "Financial Batch 5 targeted receivables contract check passed."
