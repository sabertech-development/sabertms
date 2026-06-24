$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$readinessScript = Join-Path $root "scripts/financial-accounting-db-readiness.ps1"
$readinessDoc = Join-Path $root "docs/finance-accounting-db-readiness.md"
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

$scriptNeedles = @(
    "SELECT-only",
    "DATABASE_URL",
    "blocked",
    "No database URL, credential, token, raw SQL error, restricted financial value, or cross-company data was printed",
    "duplicate_invoice_numbers_per_company",
    "invalid_amount_signs",
    "bad_currency_values",
    "missing_company_scope",
    "paid_closed_invoice_immutability_candidates"
)

$docNeedles = @(
    "Status: blocked_without_approved_database_target",
    "SELECT-only checks only",
    "No fake/demo rows",
    "No destructive writes",
    "Duplicate invoice numbers per company",
    "Invalid date windows",
    "Missing customer/load links",
    "Orphan payments",
    "Orphan adjustments",
    "Invalid amount signs",
    "Bad currency values",
    "Dispute integrity",
    "Paid/closed invoice immutability",
    "Role grants",
    "Tenant company scope",
    "Restricted-field redaction safety",
    "DATABASE_URL is not configured"
)

$freezeNeedles = @(
    "Accounting Batch 8 - Database Readiness, Backfill, And Data Integrity Evidence",
    "blocked_without_approved_database_target",
    "scripts/financial-accounting-db-readiness.ps1",
    "docs/finance-accounting-db-readiness.md",
    "duplicate invoice numbers per company",
    "invalid date windows",
    "missing customer/load links",
    "orphan payments",
    "orphan adjustments",
    "restricted-field redaction safety",
    "Route impact: no browser or API route changed"
)

$routeNeedles = @(
    "Accounting Batch 8 database readiness, backfill, and data integrity evidence",
    "no browser route, API route, or middleware route changed",
    "financial-accounting-db-readiness.ps1",
    "blocked_without_approved_database_target",
    "DATABASE_URL is not configured",
    "No HTTP route",
    "destructive write"
)

foreach ($needle in $scriptNeedles) { Require-Needle -Path $readinessScript -Needle $needle }
foreach ($needle in $docNeedles) { Require-Needle -Path $readinessDoc -Needle $needle }
foreach ($needle in $freezeNeedles) { Require-Needle -Path $docs -Needle $needle }
foreach ($needle in $routeNeedles) { Require-Needle -Path $routes -Needle $needle }

$planContent = Get-Content -Raw -Path $plan
if ($planContent.Contains("### Accounting Batch 8 - Database Readiness, Backfill, And Data Integrity Evidence")) {
    throw "Accounting Batch 8 still exists in financial.md"
}

Write-Host "Financial Batch 8 targeted database readiness check passed."
