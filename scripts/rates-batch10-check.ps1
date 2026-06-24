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
    "rating_engine_context",
    "finance_rate_rating_engine_context",
    "matching hierarchy",
    "match confidence",
    "skipped-rate explanations",
    "mileage source",
    "mileage tolerance",
    "lane aliases",
    "facility aliases",
    "deterministic tie-breaker explanations",
    "origin_destination_hierarchy",
    "one_way_round_trip_directional_rules",
    "mileage_fallback",
    "zone_region_facility_postal_normalization",
    "hazmat_temp_commodity_service_modifiers",
    "precedence_conflict_resolution",
    "restricted_financial_values_redacted",
    "rating_preview_audit",
    "rating_match_decision_audit"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Rating engine depth",
    "Matching hierarchy",
    "Match confidence",
    "Skipped-rate explanations",
    "Mileage source",
    "Mileage tolerance",
    "Lane aliases",
    "Facility aliases",
    "Deterministic tie-breaker explanations",
    "Origin/destination hierarchy",
    "One-way/round-trip/directional rules",
    "Mileage fallback",
    "Zone/region/facility/postal normalization",
    "Hazmat/temp/commodity/service modifiers",
    "Precedence conflict resolution",
    "Restricted financial values redacted",
    "Rating preview audit",
    "Rating match decision audit"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 10 rating engine depth contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "rating_engine_context",
    "matching hierarchy",
    "match confidence",
    "skipped-rate explanations",
    "mileage source",
    "mileage tolerance",
    "lane aliases",
    "facility aliases",
    "deterministic tie-breaker explanations",
    "restricted financial values",
    "rating preview",
    "match decisions",
    "no new HTTP route"
)

Write-Host "Rates Batch 10 targeted static checks passed."
