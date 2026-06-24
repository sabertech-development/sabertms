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
    "pricing_detail_context",
    "finance_rate_pricing_detail_context",
    "accessorial pricing table",
    "fuel surcharge table",
    "stop-off",
    "multi-stop",
    "detention",
    "layover",
    "free-time",
    "weekend",
    "holiday",
    "after-hours",
    "hazmat",
    "temperature",
    "commodity",
    "customer bill vs carrier pay governance",
    "buy_side_values_permission_gated",
    "restricted_schedules_permission_gated",
    "minimum_maximum_tier_interactions",
    "impossible_pricing_combination_validation",
    "governed_accessorial_fuel_approval_evidence"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Pricing detail depth",
    "Accessorial pricing table",
    "Fuel surcharge table",
    "Stop-off",
    "Multi-stop",
    "Detention",
    "Layover",
    "Free-time",
    "Weekend",
    "Holiday",
    "After-hours",
    "Hazmat",
    "Temperature",
    "Commodity",
    "Customer bill vs carrier pay governance",
    "Buy-side values restricted",
    "Restricted schedules permissioned",
    "Minimum/maximum tier interactions",
    "Impossible pricing combination validation",
    "Approval/evidence required"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 9 pricing detail depth contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "pricing_detail_context",
    "accessorial pricing table",
    "fuel surcharge table",
    "stop-off",
    "multi-stop",
    "detention",
    "layover",
    "free-time",
    "weekend",
    "holiday",
    "after-hours",
    "hazmat",
    "temperature",
    "commodity",
    "customer bill vs carrier pay governance",
    "buy-side values",
    "restricted schedules",
    "approval/evidence",
    "no new HTTP route"
)

Write-Host "Rates Batch 9 targeted static checks passed."
