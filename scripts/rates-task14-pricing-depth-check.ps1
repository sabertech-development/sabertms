$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw
$Missing = @()

foreach ($Marker in @(
    'get(get_finance_rate_pricing).patch(update_finance_rate_pricing)',
    "async fn get_finance_rate_pricing",
    "async fn update_finance_rate_pricing",
    "finance_rate_structured_pricing_context",
    "structured_accessorial_tables",
    "fuel_surcharge_tables",
    "fuel_index_source",
    "minimum_charge_rules",
    "maximum_charge_rules",
    "tier_thresholds",
    "stop_off_pricing",
    "multi_stop_pricing",
    "detention_pricing",
    "layover_pricing",
    "free_time_pricing",
    "weekend_pricing",
    "holiday_pricing",
    "after_hours_pricing",
    "hazmat_modifier",
    "temperature_control_modifier",
    "commodity_modifier",
    "service_level_modifier",
    "mode_modifier",
    "equipment_modifier",
    "finance_rate_margin_required",
    "pricing_not_hidden_in_notes",
    "finance_rate_pricing_update"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing pricing marker $Marker"
    }
}

foreach ($Marker in @(
    "Accessorial pricing table",
    "Fuel surcharge table",
    "Tiered pricing",
    "Compact tier table",
    "Negative tier validation",
    "Hazmat/temp/commodity/service modifiers",
    "Billing accessorials",
    "Carrier accessorials"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing pricing UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 14 accessorial fuel tier and modifier pricing route impact",
    "GET /api/finance/rates/:rate_id/pricing",
    "PATCH /api/finance/rates/:rate_id/pricing",
    "finance.rates.write",
    "finance.rates.margin",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "pricing_not_hidden_in_notes"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 14 marker $Marker"
    }
}

if ($Backlog -match "### Task 14 - Implement Accessorial, Fuel, Tier, And Modifier Pricing") {
    $Missing += "rates.md: Task 14 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 14 pricing depth contract passed."
