$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-pickup-appointment-scheduling-integration.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_pickup_appointment_scheduling_store',
    'shipper_pickup_appointment_scheduling_workflow_link',
    'shipper_pickup_appointment_scheduling_failure_surface',
    'shipper_pickup_appointment_scheduling_credentials_redaction',
    'shipper_pickup_appointment_scheduling_audit'
)

$terms = @(
    'ShipperPickupAppointmentSchedulingIntegrationPolicy',
    'ShipperPickupAppointmentSchedulingIntegration',
    'shipper_pickup_appointment_scheduling_integration_policies',
    'shipper_pickup_appointment_scheduling_rows',
    'shipper_pickup_appointment_scheduling_credential_value',
    'scheduling_provider',
    'portal_url',
    'credentials_reference',
    'enabled',
    'supported_appointment_types',
    'last_sync_state',
    'new_load_link',
    'loads_link',
    'tracking_link',
    'last_failure_state',
    'audit_state',
    'shipper_pickup_appointment_scheduling_integration_contract_links_failures_and_audits'
) + $controls

$docTerms = @(
    'Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state',
    'Link scheduling integration to New Load, Loads, and Tracking',
    'Surface scheduling failures without exposing credentials',
    'Audit integration changes',
    'shipper_pickup_appointment_scheduling_update',
    'shipper_pickup_appointment_scheduling_credentials_redacted',
    'shipper_pickup_appointment_scheduling_link_missing',
    'shipper_pickup_appointment_scheduling_failure',
    'shipper_pickup_appointment_scheduling_audit_failed',
    'scripts/shippers-pickup-appointment-scheduling-check.ps1',
    'Shippers pickup appointment scheduling integration contract passed.'
) + $controls

$routeTerms = @(
    'Shipper pickup appointment scheduling integration is documented in `docs/shippers-pickup-appointment-scheduling-integration.md`',
    'scripts/shippers-pickup-appointment-scheduling-check.ps1',
    'ShipperPickupAppointmentSchedulingIntegrationPolicy',
    'ShipperPickupAppointmentSchedulingIntegration',
    'shipper_pickup_appointment_scheduling_integration_policies',
    'shipper_pickup_appointment_scheduling_rows',
    'shipper_pickup_appointment_scheduling_credential_value',
    'Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state',
    'Link scheduling integration to New Load, Loads, and Tracking',
    'Surface scheduling failures without exposing credentials',
    'Audit integration changes',
    'Shippers pickup appointment scheduling integration contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper pickup appointment scheduling source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper pickup appointment scheduling documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper pickup appointment scheduling route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper pickup appointment scheduling integration is documented[\s\S]*?This pickup appointment scheduling integration pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper pickup appointment scheduling route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper pickup appointment scheduling route inventory entry: $route"
    }
}

Write-Output 'Shippers pickup appointment scheduling integration contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
