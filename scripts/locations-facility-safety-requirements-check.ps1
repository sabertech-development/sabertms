$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-facility-safety-requirements.md'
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
    'location_facility_safety_store',
    'location_facility_safety_driver_facing_permission',
    'location_facility_safety_load_instruction_link',
    'location_facility_safety_check_in_dock_rules',
    'location_facility_safety_incident_escalation',
    'location_facility_safety_audit'
)

$SourceTerms = @(
    'LocationFacilitySafetyRequirementPolicy',
    'LocationFacilitySafetyRequirement',
    'location_facility_safety_requirement_policies',
    'location_facility_safety_requirement_rows',
    'location_facility_safety_driver_value',
    'location_facility_safety_linked_to_load_instructions',
    'ppe_requirements',
    'safety_training_requirements',
    'check_in_safety_rules',
    'dock_safety_notes',
    'incident_escalation',
    'driver_facing_safety_requirements',
    'load_instruction_link',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_facility_safety_requirements_contract_stores_surfaces_links_and_audits'
) + $Controls

$DocTerms = @(
    'Location Facility Safety Requirements',
    'Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation',
    'Show driver-facing safety requirements where permissioned',
    'Link safety requirements to load instructions',
    'Audit safety requirement changes',
    'location_facility_safety_update',
    'location_facility_safety_requirement_missing',
    'location_facility_safety_permission_required',
    'location_facility_safety_instruction_link_required',
    'location_facility_safety_check_in_blocked',
    'location_facility_safety_incident_escalation_required',
    'location_facility_safety_audit_failed',
    'scripts/locations-facility-safety-requirements-check.ps1',
    'Locations facility safety requirements contract passed.'
) + $Controls

$RouteTerms = @(
    'Location facility safety requirements are documented in `docs/locations-facility-safety-requirements.md`',
    'scripts/locations-facility-safety-requirements-check.ps1',
    'LocationFacilitySafetyRequirementPolicy',
    'LocationFacilitySafetyRequirement',
    'location_facility_safety_requirement_policies',
    'location_facility_safety_requirement_rows',
    'location_facility_safety_driver_value',
    'location_facility_safety_linked_to_load_instructions',
    'Store PPE requirements, safety training requirements, check-in safety rules, dock safety notes, and incident escalation',
    'Show driver-facing safety requirements where permissioned',
    'Link safety requirements to load instructions',
    'Audit safety requirement changes',
    'Locations facility safety requirements contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location facility safety source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location facility safety documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location facility safety route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location facility safety requirements are documented[\s\S]*?This facility safety requirements pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location facility safety route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location facility safety route inventory entry: $Route"
    }
}

Write-Output "Locations facility safety requirements contract passed; route_count=$($LocationRoutes.Count)"
