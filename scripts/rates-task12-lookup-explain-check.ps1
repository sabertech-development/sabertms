$ErrorActionPreference = "Stop"
$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw
$Missing = @()
foreach ($Marker in @(
    'route("/lookup", post(lookup_finance_rate))',
    'route("/explain", post(explain_finance_rate))',
    "async fn lookup_finance_rate",
    "async fn explain_finance_rate",
    "input_contract",
    "matched_rate",
    "no_match_reason",
    "multi_match_reason",
    "expired_match_reason",
    "skipped_rates",
    "winning_precedence",
    "calculation_breakdown",
    "formula_version",
    "confidence",
    "redaction_state",
    "deterministic_matching",
    '"creates_loads": false',
    '"creates_invoices": false',
    '"creates_carrier_payments": false',
    '"creates_settlements": false',
    '"creates_exports": false',
    '"creates_fake_usage": false'
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing lookup/explain marker $Marker"
    }
}
foreach ($Input in @("customer","carrier","origin","destination","mode","equipment","service_level","effective_date","miles_units","accessorials","hazmat","temperature_control","commodity","pickup_delivery_date","currency","rate_book","portal_visibility_context")) {
    if ($Backend -notmatch [regex]::Escape($Input)) { $Missing += "backend/src/api/finance_rates.rs: missing input $Input" }
}
foreach ($Marker in @("Rates Task 12 rating lookup and explainability route impact","POST /api/finance/rates/lookup","POST /api/finance/rates/explain","finance.rates.margin","never create loads","fake usage")) {
    if ($Routes -notmatch [regex]::Escape($Marker)) { $Missing += "apiroutes.md: missing Task 12 marker $Marker" }
}
if ($Backlog -match "### Task 12 - Implement Rating Lookup And Explainability") { $Missing += "rates.md: Task 12 was not removed after completion" }
if ($Missing.Count -gt 0) { $Missing | ForEach-Object { Write-Error $_ }; exit 1 }
Write-Host "Rates Task 12 lookup and explainability contract passed."
