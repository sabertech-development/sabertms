$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (!(Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($needle in $Needles) {
        if (!$content.Contains($needle)) {
            throw "Missing '$needle' in $Path"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "rate_book_context",
    "finance_rate_book_context",
    "customer rate books",
    "carrier rate books",
    "contract rate books",
    "tariff rate books",
    "spot/quote rate books",
    "rate groups",
    "rate packages",
    "source_of_truth_hierarchy",
    "parent_child_replacement",
    "renewal_relationships",
    "supersede_relationships",
    "ownership_metadata",
    "expanded_lifecycle_states",
    "rate_book_permissions",
    "rate_book_audit"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Rate books",
    "Customer rate books",
    "Carrier rate books",
    "Contract rate books",
    "Tariff rate books",
    "Spot/quote rate books",
    "Rate book detail",
    "Rows",
    "Groups",
    "Packages",
    "Owner",
    "Approval state",
    "Effective window",
    "Version history",
    "Evidence",
    "Renewal workflow",
    "Customer-specific rate book view",
    "Carrier-specific rate book view"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 8 rate books and data model contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "rate_book_context",
    "customer rate books",
    "carrier rate books",
    "contract rate books",
    "tariff rate books",
    "spot/quote rate books",
    "rate groups",
    "rate packages",
    "source-of-truth hierarchy",
    "parent/child replacement",
    "renewal",
    "supersede",
    "ownership metadata",
    "company scope",
    "cost/margin redaction",
    "approval rules",
    "versioning",
    "audit",
    "no new HTTP route"
)

Write-Host "Rates Batch 8 targeted static checks passed."
