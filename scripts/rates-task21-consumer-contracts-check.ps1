$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/consumers", get(get_finance_rate_consumers))',
    'async fn get_finance_rate_consumers',
    'finance_rate_consumer_registry_context',
    'consumer_registry',
    'owner',
    'route_contract',
    'field_contract',
    'compatibility_risk',
    'deprecation_window',
    'replacement_field_or_route',
    'compatibility_alias',
    'finance-rate-lookup-v1',
    'finance-rate-explain-v1',
    'finance-rate-export-v1',
    'finance-rate-report-v1',
    'finance-rate-event-v1',
    'finance-rate-portal-v1',
    'unsupported_external_mutation_paths',
    'external_mutations_supported'
)

$consumerMarkers = @(
    'Loads',
    'New Load',
    'Quotes',
    'EDI tender pricing review',
    'Load Boards',
    'Accounting',
    'Carrier Payments',
    'Customer Portal',
    'Carrier Portal',
    'Reporting',
    'Documents',
    'Audit',
    'Search',
    'External APIs'
)

$frontendMarkers = @(
    'API and integration contracts',
    'API consumer outcomes',
    'Rate lookup contract',
    'Rate explanation contract',
    'Unsupported external mutation paths'
)

$routeMarkers = @(
    'Rates Task 21 downstream consumer contracts and API versioning route impact',
    'GET /api/finance/rates/consumers',
    'POST /api/finance/rates/lookup',
    'POST /api/finance/rates/explain',
    'GET /api/finance/rates/:rate_id/usage',
    'finance-rate-lookup-v1',
    'finance-rate-explain-v1',
    'finance-rate-export-v1',
    'finance-rate-report-v1',
    'finance-rate-event-v1',
    'finance-rate-portal-v1',
    'Unsupported mutation paths remain blocked'
)

foreach ($marker in $backendMarkers + $consumerMarkers) {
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

if ($tasks -like "*Task 21 - Implement Downstream Consumer Contracts And API Versioning*") {
    throw "Task 21 still present in rates.md"
}

Write-Host "Rates Task 21 consumer contracts check passed."
