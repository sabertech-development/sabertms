$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-commodity-hazmat-restrictions.md'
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
    'location_commodity_restriction_store',
    'location_commodity_hazmat_match',
    'location_commodity_new_load_blocker',
    'location_commodity_assignment_warning',
    'location_commodity_customer_carrier_linkage',
    'location_commodity_restriction_audit'
)

$SourceTerms = @(
    'LocationCommodityHazmatRestrictionPolicy',
    'LocationCommodityHazmatRestriction',
    'location_commodity_hazmat_restriction_policies',
    'location_commodity_restrictions_block_load',
    'location_commodity_restrictions_warn_assignment',
    'location_commodity_hazmat_restriction_rows',
    'prohibited_commodities',
    'restricted_commodities',
    'hazmat_classes',
    'handling_requirements',
    'approval_requirements',
    'customer_requirement_links',
    'carrier_requirement_links',
    'restriction_decisions',
    'stable_error',
    'audit_operation',
    'location_commodity_hazmat_restrictions_contract_blocks_warns_links_and_audits'
) + $Controls

$DocTerms = @(
    'Location Commodity And Hazmat Restrictions',
    'Store prohibited commodities, restricted commodities, hazmat classes, handling requirements, and approval requirements',
    'Block or warn during New Load and assignment workflows',
    'Link restrictions to customer and carrier requirements',
    'Audit restriction decisions',
    'location_commodity_restriction_blocked',
    'location_commodity_restriction_warning',
    'location_hazmat_class_blocked',
    'location_commodity_approval_required',
    'location_commodity_restriction_audit_failed',
    'location_commodity_restriction_update',
    'scripts/locations-commodity-hazmat-restrictions-check.ps1',
    'Locations commodity and hazmat restrictions contract passed.'
) + $Controls

$RouteTerms = @(
    'Location commodity and hazmat restrictions are documented in `docs/locations-commodity-hazmat-restrictions.md`',
    'scripts/locations-commodity-hazmat-restrictions-check.ps1',
    'LocationCommodityHazmatRestrictionPolicy',
    'LocationCommodityHazmatRestriction',
    'location_commodity_hazmat_restriction_policies',
    'location_commodity_restrictions_block_load',
    'location_commodity_restrictions_warn_assignment',
    'location_commodity_hazmat_restriction_rows',
    'Store prohibited commodities, restricted commodities, hazmat classes, handling requirements, and approval requirements',
    'Block or warn during New Load and assignment workflows',
    'Link restrictions to customer and carrier requirements',
    'Audit restriction decisions',
    'Locations commodity and hazmat restrictions contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location commodity hazmat source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location commodity hazmat documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location commodity hazmat route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location commodity and hazmat restrictions are documented[\s\S]*?This commodity and hazmat restrictions pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location commodity and hazmat restrictions route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location commodity and hazmat route inventory entry: $Route"
    }
}

Write-Output "Locations commodity and hazmat restrictions contract passed; route_count=$($LocationRoutes.Count)"
