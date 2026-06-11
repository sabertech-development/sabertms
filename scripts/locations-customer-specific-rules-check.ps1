$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-customer-specific-rules.md'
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
    'location_customer_rule_store',
    'location_customer_rule_matching',
    'location_customer_rule_load_creation_conflict',
    'location_customer_rule_new_load_conflict',
    'location_customer_rule_audit'
)

$SourceTerms = @(
    'LocationCustomerSpecificRulePolicy',
    'LocationCustomerSpecificRule',
    'location_customer_specific_rule_policies',
    'location_customer_rule_matches',
    'location_customer_rule_conflicts',
    'location_customer_specific_rule_rows',
    'customer_id',
    'customer_name',
    'appointment_overrides',
    'access_overrides',
    'document_overrides',
    'geofence_overrides',
    'detention_overrides',
    'instruction_overrides',
    'conflict_state',
    'conflict_messages',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_customer_specific_rules_contract_stores_matches_surfaces_and_audits'
) + $Controls

$DocTerms = @(
    'Location Customer-Specific Rules',
    'Store customer-specific appointment, access, document, geofence, detention, and instruction overrides',
    'Apply rules when the location is used for that customer',
    'Surface conflicts before load creation',
    'Audit customer-specific rule changes',
    'location_customer_rule_conflict',
    'location_customer_rule_customer_mismatch',
    'location_customer_rule_load_conflict',
    'location_customer_rule_audit_failed',
    'location_customer_rule_update',
    'scripts/locations-customer-specific-rules-check.ps1',
    'Locations customer-specific rules contract passed.'
) + $Controls

$RouteTerms = @(
    'Location customer-specific rules are documented in `docs/locations-customer-specific-rules.md`',
    'scripts/locations-customer-specific-rules-check.ps1',
    'LocationCustomerSpecificRulePolicy',
    'LocationCustomerSpecificRule',
    'location_customer_specific_rule_policies',
    'location_customer_rule_matches',
    'location_customer_rule_conflicts',
    'location_customer_specific_rule_rows',
    'Store customer-specific appointment, access, document, geofence, detention, and instruction overrides',
    'Apply rules when the location is used for that customer',
    'Surface conflicts before load creation',
    'Audit customer-specific rule changes',
    'Locations customer-specific rules contract passed.',
    'customer_id',
    'customer_name'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location customer rule source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location customer rule documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location customer rule route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location customer-specific rules are documented[\s\S]*?This customer-specific rules pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location customer-specific rules route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location customer-specific rules route inventory entry: $Route"
    }
}

Write-Output "Locations customer-specific rules contract passed; route_count=$($LocationRoutes.Count)"
