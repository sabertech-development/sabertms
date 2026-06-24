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
    "ACCOUNTING_LIFECYCLE_STATES",
    "ACCOUNTING_LIFECYCLE_ACTION_POLICY",
    "/accounting/invoices/:invoice_id",
    "selected-invoice scoped",
    "confirmation required",
    "Submit confirmation",
    "Void confirmation",
    "stale version guard",
    "lifecycle actions disabled until route-backed detail loads",
    "Request::get(&format!(""/api/finance/accounting/{id}""))",
    "draft",
    "issued",
    "sent",
    "partially paid",
    "paid",
    "overdue",
    "disputed",
    "adjusted",
    "voided",
    "written off",
    "closed"
)

$backendNeedles = @(
    "ACCOUNTING_LIFECYCLE_STATES",
    "ACCOUNTING_IMMUTABLE_STATES",
    "EXPECTED_VERSION_HEADER",
    "finance_invoice_lifecycle_contract_context",
    "selected_invoice_scope_required",
    "confirmation_required_for_financial_mutations",
    "stale_version_guard",
    "finance_invoice_stale_version",
    "finance_invoice_submitted_immutable",
    "finance_invoice_packet_not_ready",
    "finance_invoice_void_reason_required",
    "finance_invoice_submit",
    "finance_invoice_void",
    "x-sabertms-csrf",
    "idempotency-key",
    "if-match"
)

$docNeedles = @(
    "Accounting Batch 3 - Invoice Detail And Lifecycle Contracts",
    "/accounting/invoices/:invoice_id",
    "GET /api/finance/accounting/:accounting_id",
    "PATCH /api/finance/accounting/invoices/:invoice_id",
    "POST /api/finance/accounting/invoices/:invoice_id/submit",
    "POST /api/finance/accounting/invoices/:invoice_id/void",
    "draft, issued, sent, partially paid, paid, overdue, disputed, adjusted, voided, written off, closed",
    "selected-invoice scoped",
    "confirmation required",
    "finance_invoice_stale_version",
    "finance_invoice_submitted_immutable",
    "audit evidence",
    "restricted financial redaction"
)

$routeNeedles = @(
    "Accounting Batch 3 invoice detail and lifecycle contract",
    "/accounting/invoices/:invoice_id",
    "GET /api/finance/accounting/:accounting_id",
    "PATCH /api/finance/accounting/invoices/:invoice_id",
    "POST /api/finance/accounting/invoices/:invoice_id/submit",
    "POST /api/finance/accounting/invoices/:invoice_id/void",
    "draft, issued, sent, partially paid, paid, overdue, disputed, adjusted, voided, written off, closed",
    "finance_invoice_stale_version",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "if-match"
)

foreach ($needle in $frontendNeedles) { Require-Needle -Path $frontend -Needle $needle }
foreach ($needle in $backendNeedles) { Require-Needle -Path $backend -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 3 - Invoice Detail And Lifecycle Contracts")) {
    throw "Accounting Batch 3 still exists in financial.md"
}

Write-Host "Financial Batch 3 targeted lifecycle contract check passed."
