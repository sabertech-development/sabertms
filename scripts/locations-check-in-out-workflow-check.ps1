$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-check-in-out-workflow.md'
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
    'location_check_in_out_store',
    'location_check_in_out_state_transition',
    'location_check_in_out_tracking_link',
    'location_check_in_out_detention_link',
    'location_check_in_out_manual_correction_audit',
    'location_check_in_out_exception_management'
)

$SourceTerms = @(
    'LocationCheckInOutWorkflowPolicy',
    'LocationCheckInOutState',
    'location_check_in_out_workflow_policies',
    'location_check_in_out_state_rows',
    'location_check_in_out_is_checked_in',
    'location_check_in_out_is_checked_out',
    'location_check_in_out_requires_manual_correction_audit',
    'check_in_time',
    'check_out_time',
    'driver_id',
    'load_id',
    'appointment_id',
    'guard_shack_status',
    'dock_assignment',
    'exceptions',
    'tracking_event_link',
    'detention_event_link',
    'manual_correction_reason',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_check_in_out_workflow_contract_tracks_links_corrects_and_tests_state'
) + $Controls

$DocTerms = @(
    'Location Facility Check-In And Check-Out Workflow',
    'Track check-in time, check-out time, driver, load, appointment, guard shack status, dock assignment, and exceptions',
    'Link check-in/out to Tracking and detention',
    'Support manual correction with audit',
    'Add tests for check-in/out state',
    'location_check_in_out_update',
    'location_check_in_out_invalid_state',
    'location_check_in_out_tracking_link_required',
    'location_check_in_out_detention_link_required',
    'location_check_in_out_manual_correction_reason_required',
    'location_check_in_out_audit_failed',
    'scripts/locations-check-in-out-workflow-check.ps1',
    'Locations check-in/out workflow contract passed.'
) + $Controls

$RouteTerms = @(
    'Location check-in/out workflow is documented in `docs/locations-check-in-out-workflow.md`',
    'scripts/locations-check-in-out-workflow-check.ps1',
    'LocationCheckInOutWorkflowPolicy',
    'LocationCheckInOutState',
    'location_check_in_out_workflow_policies',
    'location_check_in_out_state_rows',
    'location_check_in_out_is_checked_in',
    'location_check_in_out_is_checked_out',
    'Track check-in time, check-out time, driver, load, appointment, guard shack status, dock assignment, and exceptions',
    'Link check-in/out to Tracking and detention',
    'Support manual correction with audit',
    'Add tests for check-in/out state',
    'Locations check-in/out workflow contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location check-in/out source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location check-in/out documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location check-in/out route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location check-in/out workflow is documented[\s\S]*?This check-in/out workflow pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location check-in/out route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location check-in/out route inventory entry: $Route"
    }
}

Write-Output "Locations check-in/out workflow contract passed; route_count=$($LocationRoutes.Count)"
