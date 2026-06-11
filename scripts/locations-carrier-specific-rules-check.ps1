$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-carrier-specific-rules.md'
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
    'location_carrier_rule_store',
    'location_carrier_rule_assignment_evaluation',
    'location_carrier_rule_loads_blocker',
    'location_carrier_rule_new_load_blocker',
    'location_carrier_rule_audit'
)

$SourceTerms = @(
    'LocationCarrierSpecificRulePolicy',
    'LocationCarrierSpecificRule',
    'location_carrier_specific_rule_policies',
    'location_carrier_rules_block_assignment',
    'location_carrier_specific_rule_rows',
    'carrier_id',
    'carrier_name',
    'check_in_rules',
    'access_rules',
    'yard_rules',
    'appointment_rules',
    'parking_rules',
    'instruction_rules',
    'assignment_blockers',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_carrier_specific_rules_contract_stores_blocks_surfaces_and_audits'
) + $Controls

$DocTerms = @(
    'Location Carrier-Specific Rules',
    'Store carrier-specific check-in, access, yard, appointment, parking, and instruction rules',
    'Apply rules when the location is used with that carrier',
    'Surface conflicts before assignment',
    'Audit carrier-specific rule changes',
    'location_carrier_rule_blocked',
    'location_carrier_rule_assignment_blocked',
    'location_carrier_rule_preferred_context_missing',
    'location_carrier_rule_audit_failed',
    'location_carrier_rule_update',
    'scripts/locations-carrier-specific-rules-check.ps1',
    'Locations carrier-specific rules contract passed.'
) + $Controls

$RouteTerms = @(
    'Location carrier-specific rules are documented in `docs/locations-carrier-specific-rules.md`',
    'scripts/locations-carrier-specific-rules-check.ps1',
    'LocationCarrierSpecificRulePolicy',
    'LocationCarrierSpecificRule',
    'location_carrier_specific_rule_policies',
    'location_carrier_rules_block_assignment',
    'location_carrier_specific_rule_rows',
    'Store carrier-specific check-in, access, yard, appointment, parking, and instruction rules',
    'Apply rules when the location is used with that carrier',
    'Surface conflicts before assignment',
    'Audit carrier-specific rule changes',
    'Locations carrier-specific rules contract passed.',
    'carrier_id',
    'carrier_name'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location carrier rule source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location carrier rule documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location carrier rule route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location carrier-specific rules are documented[\s\S]*?This carrier-specific rules pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location carrier-specific rules route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location carrier-specific rules route inventory entry: $Route"
    }
}

Write-Output "Locations carrier-specific rules contract passed; route_count=$($LocationRoutes.Count)"
