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
    "ACCOUNTING_CORRECTION_WORKFLOWS",
    "Dispute status",
    "Dispute reason",
    "Dispute owner",
    "Amount under dispute",
    "Evidence links",
    "Resolution path",
    "Next safe action",
    "Adjustment",
    "Credit memo",
    "Write-off",
    "Rebill",
    "selected-invoice scoped",
    "permissioned"
)

$backendNeedles = @(
    "ACCOUNTING_CORRECTION_WORKFLOWS",
    "ACCOUNTING_CORRECTION_REQUIRED_EVIDENCE",
    "finance_invoice_correction_contract_context",
    "customer dispute",
    "adjustment",
    "credit memo",
    "write-off",
    "rebill",
    "reason",
    "audit reference",
    "amount validation",
    "currency validation",
    "customer scope",
    "immutable prior evidence",
    "destructive_correction_paths_blocked",
    "finance_invoice_correction_route_unsupported",
    "finance_invoice_correction_reason_required",
    "finance_invoice_correction_amount_invalid",
    "finance_invoice_correction_currency_invalid",
    "finance_invoice_correction_prior_evidence_required"
)

$docNeedles = @(
    "Accounting Batch 4 - Customer Disputes, Adjustments, Credits, And Rebill Controls",
    "customer dispute",
    "adjustment",
    "credit memo",
    "write-off",
    "rebill",
    "selected-invoice scoped",
    "reason, audit reference, amount validation, currency validation, customer scope, and immutable prior evidence",
    "destructive correction paths are blocked",
    "sensitive notes, customer financial terms, margin, carrier costs, bank references, and tax identifiers",
    "actor, company, invoice, action, reason, before/after state, amount, currency, and correlation id",
    "finance_invoice_correction_route_unsupported"
)

$routeNeedles = @(
    "Accounting Batch 4 dispute, adjustment, credit, and rebill controls",
    "GET /api/finance/accounting/:accounting_id",
    "correction_contract",
    "customer dispute",
    "adjustment",
    "credit memo",
    "write-off",
    "rebill",
    "finance_invoice_correction_route_unsupported",
    "No dispute, adjustment, credit memo, write-off, or rebill mutation route is added"
)

foreach ($needle in $frontendNeedles) { Require-Needle -Path $frontend -Needle $needle }
foreach ($needle in $backendNeedles) { Require-Needle -Path $backend -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 4 - Customer Disputes, Adjustments, Credits, And Rebill Controls")) {
    throw "Accounting Batch 4 still exists in financial.md"
}

Write-Host "Financial Batch 4 targeted correction contract check passed."
