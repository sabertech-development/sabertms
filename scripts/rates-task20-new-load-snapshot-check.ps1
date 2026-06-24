$ErrorActionPreference = "Stop"

$ratesBackend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$loadsBackend = Get-Content "backend/src/api/loadboard.rs" -Raw
$loadsFrontend = Get-Content "frontend/src/pages/loads.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$ratesMarkers = @(
    'effective_status',
    'approval_state',
    'GET /api/finance/rates'
)

$loadMarkers = @(
    'pub selected_rate_id: Option<Uuid>',
    'pub selected_rate_snapshot: Option<serde_json::Value>',
    'validate_create_load_selected_rate_snapshot',
    'selected_rate_snapshot_required',
    'selected_rate_snapshot_mismatch',
    'selected_rate_not_active',
    'selected_rate_not_approved',
    'selected_rate_snapshot_incomplete',
    'formula_version',
    'pricing_snapshot',
    'accessorial_references',
    'fuel_references',
    'selected_actor',
    'selected_timestamp',
    'selected_rate_snapshot_immutable',
    'later_rate_edits_do_not_rewrite_load_financial_basis'
)

$frontendMarkers = @(
    'NEW_LOAD_SELECTED_RATE_SELECTOR_ROUTE',
    '/api/finance/rates?effective_status=active&approval_state=approved',
    'new_load_selected_rate_selector_route',
    'customer',
    'carrier',
    'lane',
    'mode',
    'equipment',
    'service_level',
    'commodity',
    'hazmat',
    'effective_date',
    'new_load_selected_rate_snapshot_payload'
)

$routeMarkers = @(
    'Rates Task 20 New Load rate selection and snapshot route impact',
    'GET /api/finance/rates?effective_status=active&approval_state=approved',
    'POST /api/loadboard/loads',
    'selected_rate_id',
    'selected_rate_snapshot',
    'selected_rate_snapshot_immutable=true',
    'later_rate_edits_do_not_rewrite_load_financial_basis=true',
    'selected_rate_not_active',
    'selected_rate_not_approved',
    'selected_rate_snapshot_mismatch',
    'selected_rate_snapshot_incomplete'
)

foreach ($marker in $ratesMarkers) {
    if ($ratesBackend -notlike "*$marker*") {
        throw "Missing rates backend marker: $marker"
    }
}

foreach ($marker in $loadMarkers) {
    if ($loadsBackend -notlike "*$marker*") {
        throw "Missing load backend marker: $marker"
    }
}

foreach ($marker in $frontendMarkers) {
    if ($loadsFrontend -notlike "*$marker*") {
        throw "Missing frontend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 20 - Implement New Load Rate Selection And Snapshot*") {
    throw "Task 20 still present in rates.md"
}

Write-Host "Rates Task 20 New Load rate selection and snapshot check passed."
