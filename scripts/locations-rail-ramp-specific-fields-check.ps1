$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-rail-ramp-specific-fields.md'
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
    'location_rail_ramp_fields_store',
    'location_rail_ramp_intermodal_link',
    'location_rail_ramp_blocker_surface',
    'location_rail_ramp_cutoff_grounding_rules',
    'location_rail_ramp_chassis_storage_rules',
    'location_rail_ramp_fields_audit'
)

$SourceTerms = @(
    'LocationRailRampSpecificFieldPolicy',
    'LocationRailRampSpecificFields',
    'location_rail_ramp_specific_field_policies',
    'location_rail_ramp_specific_field_rows',
    'location_rail_ramp_fields_linked_to_intermodal',
    'location_rail_ramp_has_blockers',
    'ramp_code',
    'railroad',
    'cutoff_rules',
    'grounding_rules',
    'chassis_requirements',
    'storage_rules',
    'appointment_method',
    'intermodal_link',
    'ramp_blockers',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_rail_ramp_specific_fields_contract_stores_links_blocks_and_audits'
) + $Controls

$DocTerms = @(
    'Location Rail Ramp-Specific Fields',
    'Store ramp code, railroad, cutoff rules, grounding rules, chassis requirements, storage rules, and appointment method',
    'Link ramp fields to intermodal loads',
    'Surface ramp-specific blockers',
    'Audit rail ramp field changes',
    'location_rail_ramp_fields_update',
    'location_rail_ramp_intermodal_link_required',
    'location_rail_ramp_blocker_required',
    'location_rail_ramp_rules_missing',
    'location_rail_ramp_chassis_storage_missing',
    'location_rail_ramp_fields_audit_failed',
    'scripts/locations-rail-ramp-specific-fields-check.ps1',
    'Locations rail ramp-specific fields contract passed.'
) + $Controls

$RouteTerms = @(
    'Location rail ramp-specific fields are documented in `docs/locations-rail-ramp-specific-fields.md`',
    'scripts/locations-rail-ramp-specific-fields-check.ps1',
    'LocationRailRampSpecificFieldPolicy',
    'LocationRailRampSpecificFields',
    'location_rail_ramp_specific_field_policies',
    'location_rail_ramp_specific_field_rows',
    'location_rail_ramp_fields_linked_to_intermodal',
    'location_rail_ramp_has_blockers',
    'Store ramp code, railroad, cutoff rules, grounding rules, chassis requirements, storage rules, and appointment method',
    'Link ramp fields to intermodal loads',
    'Surface ramp-specific blockers',
    'Audit rail ramp field changes',
    'Locations rail ramp-specific fields contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location rail ramp source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location rail ramp documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location rail ramp route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location rail ramp-specific fields are documented[\s\S]*?This rail ramp-specific fields pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location rail ramp-specific fields route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location rail ramp route inventory entry: $Route"
    }
}

Write-Output "Locations rail ramp-specific fields contract passed; route_count=$($LocationRoutes.Count)"
