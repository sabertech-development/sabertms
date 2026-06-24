$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    'route("/:rate_id/versions", get(get_finance_rate_versions))',
    'route("/:rate_id/activity", get(get_finance_rate_activity))',
    'route("/:rate_id/usage", get(get_finance_rate_usage))',
    'async fn get_finance_rate_versions',
    'async fn get_finance_rate_activity',
    'async fn get_finance_rate_usage',
    'finance_rate_exists',
    'GET /api/finance/rates/:rate_id/versions',
    'GET /api/finance/rates/:rate_id/activity',
    'GET /api/finance/rates/:rate_id/usage',
    'finance_rate_versions',
    'finance_rate_activity',
    'finance_rate_usage',
    'FINANCE_RATES_SUPPORT',
    'restricted_financial_fields_hidden',
    'support_details_collapsed_by_default'
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing detail route marker $Marker"
    }
}

foreach ($Section in @(
    "Summary",
    "Parties",
    "Lane/Equipment",
    "Pricing",
    "Accessorials/Fuel",
    "Effective Window",
    "Approval",
    "Conflicts",
    "Usage",
    "Version History",
    "Documents/Evidence",
    "Consumer Contracts",
    "Activity/Audit",
    "Support Details"
)) {
    if ($PageFrame -notmatch [regex]::Escape("title: `"$Section`"")) {
        $Missing += "frontend/src/page_frame.rs: missing inspector section $Section"
    }
    if ($Backend -notmatch [regex]::Escape($Section)) {
        $Missing += "backend/src/api/finance_rates.rs: missing inspector metadata section $Section"
    }
}

foreach ($Marker in @(
    "FinanceRateDetailResponse",
    "selected_rate_detail",
    "Request::get(&detail_route)",
    "GET /api/finance/rates/:rate_id",
    "rate-support-details-collapsed",
    "collapsed: true",
    "Operator-safe conflict warnings",
    "Route-backed usage visibility",
    "Consumer contracts"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing detail hydration marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 5 rate detail and inspector route impact",
    "GET /api/finance/rates/:rate_id",
    "GET /api/finance/rates/:rate_id/versions",
    "GET /api/finance/rates/:rate_id/activity",
    "GET /api/finance/rates/:rate_id/usage",
    "finance.rates.support",
    "finance.rates.margin",
    "Support Details stays collapsed"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 5 route marker $Marker"
    }
}

if ($Backlog -match "### Task 5 - Implement Rate Detail And Inspector") {
    $Missing += "rates.md: Task 5 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 5 detail and inspector contract passed."
