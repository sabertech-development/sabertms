$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-facility-security-requirements.md'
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
    'location_facility_security_store',
    'location_facility_security_sensitive_permission',
    'location_facility_security_load_instruction_link',
    'location_facility_security_access_enforcement',
    'location_facility_security_audit'
)

$SourceTerms = @(
    'LocationFacilitySecurityRequirementPolicy',
    'LocationFacilitySecurityRequirement',
    'location_facility_security_requirement_policies',
    'location_facility_security_requirement_rows',
    'location_facility_security_sensitive_value',
    'location_facility_security_linked_to_load_instructions',
    'guard_shack_process',
    'gate_code_reference',
    'badge_requirement',
    'seal_requirement',
    'escort_requirement',
    'restricted_entrance',
    'security_contact',
    'load_instruction_link',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_facility_security_requirements_contract_stores_gates_links_and_audits'
) + $Controls

$DocTerms = @(
    'Location Facility Security Requirements',
    'Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact',
    'Permission-gate sensitive security fields',
    'Link security requirements to load instructions',
    'Audit security requirement changes',
    'location_facility_security_update',
    'location_facility_security_permission_required',
    'location_facility_security_instruction_link_required',
    'location_facility_security_access_required',
    'location_facility_security_audit_failed',
    'scripts/locations-facility-security-requirements-check.ps1',
    'Locations facility security requirements contract passed.'
) + $Controls

$RouteTerms = @(
    'Location facility security requirements are documented in `docs/locations-facility-security-requirements.md`',
    'scripts/locations-facility-security-requirements-check.ps1',
    'LocationFacilitySecurityRequirementPolicy',
    'LocationFacilitySecurityRequirement',
    'location_facility_security_requirement_policies',
    'location_facility_security_requirement_rows',
    'location_facility_security_sensitive_value',
    'location_facility_security_linked_to_load_instructions',
    'Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact',
    'Permission-gate sensitive security fields',
    'Link security requirements to load instructions',
    'Audit security requirement changes',
    'Locations facility security requirements contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location facility security source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location facility security documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location facility security route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location facility security requirements are documented[\s\S]*?This facility security requirements pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location facility security route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location facility security route inventory entry: $Route"
    }
}

Write-Output "Locations facility security requirements contract passed; route_count=$($LocationRoutes.Count)"
