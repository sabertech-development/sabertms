$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-customer-specific-overrides.md'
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
    'shipper_customer_override_store',
    'shipper_customer_override_matching',
    'shipper_customer_override_load_creation_conflict',
    'shipper_customer_override_new_load_conflict',
    'shipper_customer_override_audit'
)

$sourceTerms = @(
    'ShipperCustomerSpecificOverridePolicy',
    'ShipperCustomerSpecificOverride',
    'shipper_customer_specific_override_policies',
    'shipper_customer_override_matches',
    'shipper_customer_override_conflicts',
    'shipper_customer_specific_override_rows',
    'customer_id',
    'customer_name',
    'pickup_rules',
    'access_rules',
    'document_requirements',
    'load_defaults',
    'notification_preferences',
    'appointment_behavior',
    'conflict_state',
    'conflict_messages',
    'audit_state',
    'stable_error',
    'audit_operation',
    'shipper_customer_specific_overrides_contract_stores_matches_surfaces_and_audits'
) + $controls

$docTerms = @(
    'Shipper Customer-Specific Overrides',
    'Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior',
    'Apply overrides only for matching customer and shipper combinations',
    'Surface conflicts before load creation',
    'Audit customer-specific override changes',
    'shipper_customer_override_conflict',
    'shipper_customer_override_customer_mismatch',
    'shipper_customer_override_load_conflict',
    'shipper_customer_override_audit_failed',
    'shipper_customer_override_update',
    'scripts/shippers-customer-overrides-check.ps1',
    'Shippers customer-specific overrides contract passed.'
) + $controls

$routeTerms = @(
    'Shipper customer-specific overrides are documented in `docs/shippers-customer-specific-overrides.md`',
    'scripts/shippers-customer-overrides-check.ps1',
    'ShipperCustomerSpecificOverridePolicy',
    'ShipperCustomerSpecificOverride',
    'shipper_customer_specific_override_policies',
    'shipper_customer_override_matches',
    'shipper_customer_override_conflicts',
    'shipper_customer_specific_override_rows',
    'Store customer-specific pickup rules, access rules, document requirements, load defaults, notification preferences, and appointment behavior',
    'Apply overrides only for matching customer and shipper combinations',
    'Surface conflicts before load creation',
    'Audit customer-specific override changes',
    'Shippers customer-specific overrides contract passed.',
    'customer_id',
    'customer_name'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences',
    'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins',
    'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups',
    'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality',
    'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block',
    'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete',
    'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/shippers/:id/tasks',
    'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules',
    'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules',
    'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules',
    'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents',
    'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults',
    'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules',
    'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $sourceTerms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper customer override source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper customer override documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper customer override route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper customer-specific overrides are documented[\s\S]*?This customer-specific overrides pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper customer override route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper customer override route inventory entry: $route"
    }
}

Write-Output 'Shippers customer-specific overrides contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
