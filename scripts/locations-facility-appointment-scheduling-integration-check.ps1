$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-facility-appointment-scheduling-integration.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_facility_scheduling_store',
    'location_facility_scheduling_credentials_reference',
    'location_facility_scheduling_load_tracking_link',
    'location_facility_scheduling_supported_types',
    'location_facility_scheduling_failure_surface',
    'location_facility_scheduling_audit'
)

$SourceTerms = @(
    'LocationFacilityAppointmentSchedulingIntegrationPolicy',
    'LocationFacilityAppointmentSchedulingIntegration',
    'location_facility_appointment_scheduling_integration_policies',
    'location_facility_appointment_scheduling_integration_rows',
    'location_facility_scheduling_credentials_value',
    'location_facility_scheduling_linked_to_loads_tracking',
    'location_facility_scheduling_has_failures',
    'scheduling_provider',
    'portal_url',
    'credentials_reference',
    'enabled_state',
    'supported_appointment_types',
    'last_sync_state',
    'load_link',
    'tracking_link',
    'scheduling_failures',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_facility_appointment_scheduling_integration_contract_stores_links_redacts_and_audits'
) + $Controls

$DocTerms = @(
    'Location Facility Appointment Scheduling Integration',
    'Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state',
    'Link scheduling integration to Loads and Tracking',
    'Surface scheduling failures without exposing credentials',
    'Audit integration changes',
    'location_facility_scheduling_update',
    'location_facility_scheduling_credentials_required',
    'location_facility_scheduling_link_required',
    'location_facility_scheduling_type_unsupported',
    'location_facility_scheduling_sync_failed',
    'location_facility_scheduling_audit_failed',
    'scripts/locations-facility-appointment-scheduling-integration-check.ps1',
    'Locations facility appointment scheduling integration contract passed.'
) + $Controls

$RouteTerms = @(
    'Location facility appointment scheduling integration is documented in `docs/locations-facility-appointment-scheduling-integration.md`',
    'scripts/locations-facility-appointment-scheduling-integration-check.ps1',
    'LocationFacilityAppointmentSchedulingIntegrationPolicy',
    'LocationFacilityAppointmentSchedulingIntegration',
    'location_facility_appointment_scheduling_integration_policies',
    'location_facility_appointment_scheduling_integration_rows',
    'location_facility_scheduling_credentials_value',
    'location_facility_scheduling_linked_to_loads_tracking',
    'location_facility_scheduling_has_failures',
    'Store scheduling provider, portal URL, credentials reference, enabled state, supported appointment types, and last sync state',
    'Link scheduling integration to Loads and Tracking',
    'Surface scheduling failures without exposing credentials',
    'Audit integration changes',
    'Locations facility appointment scheduling integration contract passed.'
) + $Controls

$LocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location facility scheduling source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location facility scheduling documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location facility scheduling route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location facility appointment scheduling integration is documented[\s\S]*?This facility appointment scheduling integration pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location facility appointment scheduling integration route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location facility scheduling route inventory entry: $Route"
    }
}

Write-Output "Locations facility appointment scheduling integration contract passed; route_count=$($LocationRoutes.Count)"
