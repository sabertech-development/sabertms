$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/currency-policy", get(get_finance_rate_currency_policy))',
    'route("/regional-policy", get(get_finance_rate_regional_policy))',
    'async fn get_finance_rate_currency_policy',
    'async fn get_finance_rate_regional_policy',
    'finance_rate_regional_policy_context',
    'USD-only v1',
    'usd_only_v1',
    'multi_currency_supported',
    'exchange_rate_source',
    'exchange_rate_timestamp',
    'conversion_policy',
    'rounding_policy',
    'historical_snapshot_behavior',
    'unsupported_rate_currency',
    'unsupported_rate_tax_policy',
    'unsupported_rate_fee_policy',
    'unsupported_rate_regional_policy',
    'unsupported_rate_cross_border_policy',
    'partial_pricing_allowed',
    'fail_closed_without_partial_pricing'
)

$frontendMarkers = @(
    'Currency, tax, and locale policy',
    'USD-only v1',
    'Reject non-USD rates',
    'Tax / fee treatment'
)

$routeMarkers = @(
    'Rates Task 16 currency tax fee and regional policy route impact',
    'GET /api/finance/rates/currency-policy',
    'GET /api/finance/rates/regional-policy',
    'unsupported_rate_currency',
    'partial_pricing_allowed=false'
)

foreach ($marker in $backendMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $frontendMarkers) {
    if ($frontend -notlike "*$marker*") {
        throw "Missing frontend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 16 - Implement Currency, Tax, Fee, And Regional Policy*") {
    throw "Task 16 still present in rates.md"
}

Write-Host "Rates Task 16 currency, tax, fee, and regional policy check passed."
