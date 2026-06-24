$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    '"/:rate_id/visibility"',
    'async fn get_finance_rate_visibility',
    'async fn update_finance_rate_visibility',
    'FinanceRateVisibilityMutation',
    'customer_portal_sell_rate_visibility',
    'carrier_portal_buy_rate_visibility',
    'load_board_public_rate_visibility',
    'generated_document_visibility',
    'quote_visibility',
    'api_consumer_visibility',
    'reporting_export_visibility',
    'margin_exposure_externally',
    'finance_rate_external_margin_visibility_forbidden',
    'external_margin_visibility_forbidden',
    'restricted_values_redacted',
    'tenant_scoped',
    'audited'
)

$frontendMarkers = @(
    'Customer portal visibility',
    'Carrier portal visibility',
    'External visibility',
    'Internal margin hidden',
    'Carrier cost hidden'
)

$routeMarkers = @(
    'Rates Task 24 portal and external visibility policy route impact',
    'GET /api/finance/rates/:rate_id/visibility',
    'PATCH /api/finance/rates/:rate_id/visibility',
    'finance_rate_external_margin_visibility_forbidden',
    'margin, carrier cost, skipped alternatives, and approval internals stay hidden externally',
    'tenant scope',
    'redaction'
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

if ($tasks -like "*Task 24 - Implement Portal And External Visibility Policy*") {
    throw "Task 24 still present in rates.md"
}

Write-Host "Rates Task 24 visibility policy check passed."
