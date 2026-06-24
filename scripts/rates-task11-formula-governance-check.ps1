$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    'route("/formulas", get(get_finance_rate_formulas))',
    'route("/formulas/validate", post(validate_finance_rate_formula))',
    'get(get_finance_rate_calculation_policy)',
    "async fn get_finance_rate_formulas",
    "async fn validate_finance_rate_formula",
    "async fn get_finance_rate_calculation_policy",
    "versioned_calculation_formulas",
    "decimal_precision",
    "rounding_mode",
    "unit_conversion",
    "calculation_ordering",
    "fuel_accessorial_ordering",
    "formula_version_retention",
    "deterministic_outputs",
    "historical_formula_versions_immutable",
    "rated_load_snapshots_keep_original_formula",
    "prevent_silent_historical_formula_changes",
    "raw_formulas_exposed"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing formula marker $Marker"
    }
}

foreach ($Component in @("minimum charge", "maximum charge", "tiers", "mileage", "accessorials", "fuel", "stop-off", "multi-stop", "modifiers", "taxes/fees", "margin")) {
    if ($Backend -notmatch [regex]::Escape($Component)) {
        $Missing += "backend/src/api/finance_rates.rs: missing formula component $Component"
    }
}

foreach ($Marker in @(
    "Route-backed calculation preview",
    "Permission-redacted calculation preview",
    "No raw formulas",
    "Mile rounding",
    "Recalculation workflow",
    "Recalculation blocked"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing formula UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 11 formula calculation rounding and precision route impact",
    "GET /api/finance/rates/formulas",
    "POST /api/finance/rates/formulas/validate",
    "GET /api/finance/rates/:rate_id/calculation-policy",
    "deterministic_outputs",
    "historical_formula_versions_immutable",
    "raw_formulas_exposed=false"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 11 marker $Marker"
    }
}

if ($Backlog -match "### Task 11 - Implement Formula, Calculation, Rounding, And Precision Governance") {
    $Missing += "rates.md: Task 11 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 11 formula governance contract passed."
