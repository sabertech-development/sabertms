$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$observabilityDoc = Join-Path $root "docs/finance-accounting-observability.md"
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

$observabilityNeedles = @(
    "Status: contract_metadata_sufficient_for_freeze",
    "No new Accounting observability browser route is added",
    "No new Accounting diagnostics API route is added",
    "Real metrics plumbing remains a follow-up",
    "list/detail health",
    "failed exports",
    "failed lifecycle mutations",
    "permission denials",
    "redaction decisions",
    "stale-version conflicts",
    "idempotency conflicts",
    "audit write failures",
    "dispute spikes",
    "overdue aging drift",
    "reconciliation failures",
    "finance.accounting.support",
    "Support details must remain collapsed and support-safe",
    "No browser route added",
    "No API route added"
)

$freezeNeedles = @(
    "Accounting Batch 9 - Observability Decision And Support-Safe Diagnostics",
    "contract_metadata_sufficient_for_freeze",
    "docs/finance-accounting-observability.md",
    "No new Accounting dashboard, support browser route, diagnostics API route, or middleware route is added",
    "Real metrics plumbing remains a follow-up",
    "list/detail health",
    "overdue aging drift",
    "finance.accounting.support",
    "Support details remain collapsed and support-safe"
)

$routeNeedles = @(
    "Accounting Batch 9 observability decision and support-safe diagnostics",
    "no browser route, API route, middleware route, dashboard route, or diagnostics endpoint is added",
    "docs/finance-accounting-observability.md",
    "contract metadata",
    "real metrics plumbing remains a separately approved follow-up",
    "finance.accounting.support",
    "support details collapsed and support-safe",
    "This Batch 9 observability decision adds no HTTP route"
)

foreach ($needle in $observabilityNeedles) { Require-Needle -Path $observabilityDoc -Needle $needle }
foreach ($needle in $freezeNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 9 - Observability Decision And Support-Safe Diagnostics")) {
    throw "Accounting Batch 9 still exists in financial.md"
}

Write-Host "Financial Batch 9 targeted observability decision check passed."
