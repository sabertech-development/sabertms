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
    "ACCOUNTING_EXPORT_READINESS",
    "Invoices export",
    "Aging export",
    "Disputes export",
    "Payments export",
    "Adjustments export",
    "Selected-invoice evidence export",
    "Active filters",
    "Row caps",
    "Redaction state",
    "Safe empty export",
    "Header-only empty export",
    "Export audit reference"
)

$backendNeedles = @(
    "ACCOUNTING_EXPORT_SURFACES",
    "ACCOUNTING_EXPORT_REDACTED_FIELDS",
    "finance_invoice_export_contract_context",
    "export_contract",
    "generated_at",
    "actor_user_id",
    "company",
    "filters",
    "row_count",
    "export_id",
    "redaction_state",
    "safe_empty_export",
    "header-only",
    "finance_accounting_export",
    "finance_accounting_export_failed",
    "finance_accounting_export_not_permitted",
    "margin",
    "carrier cost",
    "bank references",
    "payment notes",
    "tax identifiers",
    "settlement values",
    "sensitive customer terms"
)

$docNeedles = @(
    "Accounting Batch 6 - Export, Filing Evidence, And Financial Redaction Safety",
    "invoices, aging, disputes, payments, adjustments, and selected-invoice evidence",
    "generated timestamp, actor, company, filters, row count, export id or audit reference, and redaction state",
    "Header-only empty export",
    "finance_accounting_export",
    "margin, carrier cost, bank references, payment notes, tax identifiers, settlement values, and sensitive customer terms",
    "stable redacted errors",
    "finance_accounting_export_failed",
    "finance_accounting_export_not_permitted"
)

$routeNeedles = @(
    "Accounting Batch 6 export, filing evidence, and redaction safety",
    "GET /api/finance/accounting/export",
    "export_contract",
    "generated timestamp",
    "actor",
    "company",
    "filters",
    "row count",
    "export id",
    "redaction state",
    "Header-only empty export",
    "finance.accounting.export",
    "finance.accounting.restricted"
)

foreach ($needle in $frontendNeedles) { Require-Needle -Path $frontend -Needle $needle }
foreach ($needle in $backendNeedles) { Require-Needle -Path $backend -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 6 - Export, Filing Evidence, And Financial Redaction Safety")) {
    throw "Accounting Batch 6 still exists in financial.md"
}

Write-Host "Financial Batch 6 targeted export contract check passed."
