$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw
$Missing = @()

foreach ($Marker in @(
    'get(get_finance_rate_financial_controls).patch(update_finance_rate_financial_controls)',
    "async fn get_finance_rate_financial_controls",
    "async fn update_finance_rate_financial_controls",
    "finance_rate_financial_controls_context",
    "customer_billing_rates_separated",
    "carrier_pay_rates_separated",
    "cost_only_controls",
    "sell_only_controls",
    "separate_agreement",
    "separate_calculation_path",
    "separate_audit_event",
    "separate_redaction_behavior",
    "separate_portal_visibility",
    "margin_floor_dimensions",
    "negative_margin_blocked_without_approval",
    "finance_rate_negative_margin_approval_required",
    "finance_rate_financial_controls_update"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing financial-controls marker $Marker"
    }
}

foreach ($Scenario in @("low-margin", "high-cost", "backdated", "future-dated", "expired-use", "manual-override")) {
    if ($Backend -notmatch [regex]::Escape($Scenario)) {
        $Missing += "backend/src/api/finance_rates.rs: missing scenario $Scenario"
    }
}

foreach ($Marker in @(
    "Customer bill vs carrier pay separation",
    "Customer bill vs carrier pay governance",
    "Commercial and financial controls",
    "Minimum margin floor",
    "Separate calculation paths"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing financial UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 15 sell buy separation and financial controls route impact",
    "GET /api/finance/rates/:rate_id/financial-controls",
    "PATCH /api/finance/rates/:rate_id/financial-controls",
    "finance.rates.write",
    "finance.rates.margin",
    "finance_rate_negative_margin_approval_required",
    "idempotency-key"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 15 marker $Marker"
    }
}

if ($Backlog -match "### Task 15 - Implement Sell/Buy Separation And Financial Controls") {
    $Missing += "rates.md: Task 15 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 15 financial controls contract passed."
