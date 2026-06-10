$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-carrier-specific-restrictions.md'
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
    'shipper_carrier_restriction_store',
    'shipper_carrier_restriction_assignment_evaluation',
    'shipper_carrier_restriction_loads_blocker',
    'shipper_carrier_restriction_new_load_blocker',
    'shipper_carrier_restriction_audit'
)

$terms = @(
    'ShipperCarrierSpecificRestrictionPolicy',
    'ShipperCarrierSpecificRestriction',
    'shipper_carrier_specific_restriction_policies',
    'shipper_carrier_restrictions_block_assignment',
    'shipper_carrier_specific_restriction_rows',
    'carrier_id',
    'carrier_name',
    'pickup_restrictions',
    'access_limits',
    'blocked_carrier',
    'preferred_carrier',
    'appointment_handling_rules',
    'assignment_blockers',
    'audit_state',
    'shipper_carrier_specific_restrictions_contract_stores_blocks_surfaces_and_audits'
) + $controls

$docTerms = @(
    'Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules',
    'Evaluate restrictions during carrier assignment',
    'Surface blockers in Loads and New Load',
    'Audit carrier-specific restriction changes',
    'shipper_carrier_restriction_blocked',
    'shipper_carrier_restriction_preferred_context_missing',
    'shipper_carrier_restriction_assignment_blocked',
    'shipper_carrier_restriction_audit_failed',
    'shipper_carrier_restriction_update',
    'scripts/shippers-carrier-restrictions-check.ps1',
    'Shippers carrier-specific restrictions contract passed.'
) + $controls

$routeTerms = @(
    'Shipper carrier-specific restrictions are documented in `docs/shippers-carrier-specific-restrictions.md`',
    'scripts/shippers-carrier-restrictions-check.ps1',
    'ShipperCarrierSpecificRestrictionPolicy',
    'ShipperCarrierSpecificRestriction',
    'shipper_carrier_specific_restriction_policies',
    'shipper_carrier_restrictions_block_assignment',
    'shipper_carrier_specific_restriction_rows',
    'Store carrier-specific pickup restrictions, access limits, blocked carriers, preferred carriers, and appointment handling rules',
    'Evaluate restrictions during carrier assignment',
    'Surface blockers in Loads and New Load',
    'Audit carrier-specific restriction changes',
    'Shippers carrier-specific restrictions contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper carrier restriction source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper carrier restriction documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper carrier restriction route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper carrier-specific restrictions are documented[\s\S]*?This carrier-specific restrictions pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper carrier restriction route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper carrier restriction route inventory entry: $route"
    }
}

Write-Output 'Shippers carrier-specific restrictions contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
