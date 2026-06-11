$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-port-specific-fields.md'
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
    'location_port_fields_store',
    'location_port_drayage_intermodal_link',
    'location_port_credentials_permission',
    'location_port_cutoff_container_chassis_rules',
    'location_port_demurrage_notes',
    'location_port_fields_audit'
)

$SourceTerms = @(
    'LocationPortSpecificFieldPolicy',
    'LocationPortSpecificFields',
    'location_port_specific_field_policies',
    'location_port_specific_field_rows',
    'location_port_credentials_value',
    'location_port_fields_linked_to_drayage_intermodal',
    'port_code',
    'terminal_code',
    'appointment_system',
    'cutoff_rules',
    'container_rules',
    'chassis_rules',
    'demurrage_notes',
    'required_credentials_reference',
    'drayage_link',
    'intermodal_link',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_port_specific_fields_contract_stores_links_gates_and_audits'
) + $Controls

$DocTerms = @(
    'Location Port-Specific Fields',
    'Store port code, terminal code, appointment system, cutoff rules, container rules, chassis rules, demurrage notes, and required credentials reference',
    'Link port fields to drayage and intermodal loads',
    'Permission-gate credential references',
    'Audit port field changes',
    'location_port_fields_update',
    'location_port_fields_drayage_link_required',
    'location_port_fields_intermodal_link_required',
    'location_port_credentials_permission_required',
    'location_port_rules_missing',
    'location_port_fields_audit_failed',
    'scripts/locations-port-specific-fields-check.ps1',
    'Locations port-specific fields contract passed.'
) + $Controls

$RouteTerms = @(
    'Location port-specific fields are documented in `docs/locations-port-specific-fields.md`',
    'scripts/locations-port-specific-fields-check.ps1',
    'LocationPortSpecificFieldPolicy',
    'LocationPortSpecificFields',
    'location_port_specific_field_policies',
    'location_port_specific_field_rows',
    'location_port_credentials_value',
    'location_port_fields_linked_to_drayage_intermodal',
    'Store port code, terminal code, appointment system, cutoff rules, container rules, chassis rules, demurrage notes, and required credentials reference',
    'Link port fields to drayage and intermodal loads',
    'Permission-gate credential references',
    'Audit port field changes',
    'Locations port-specific fields contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location port fields source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location port fields documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location port fields route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location port-specific fields are documented[\s\S]*?This port-specific fields pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location port-specific fields route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location port fields route inventory entry: $Route"
    }
}

Write-Output "Locations port-specific fields contract passed; route_count=$($LocationRoutes.Count)"
