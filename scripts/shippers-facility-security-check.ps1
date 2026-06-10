$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-facility-security-requirements.md'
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
    'shipper_facility_security_store',
    'shipper_facility_security_sensitive_permission',
    'shipper_facility_security_pickup_instruction_link',
    'shipper_facility_security_access_enforcement',
    'shipper_facility_security_audit'
)

$terms = @(
    'ShipperFacilitySecurityRequirementPolicy',
    'ShipperFacilitySecurityRequirement',
    'shipper_facility_security_requirement_policies',
    'shipper_facility_security_rows',
    'shipper_facility_security_sensitive_value',
    'guard_shack_process',
    'gate_code_reference',
    'badge_requirement',
    'seal_requirement',
    'escort_requirement',
    'restricted_entrance',
    'security_contact',
    'pickup_instruction_link',
    'audit_state',
    'shipper_facility_security_requirements_contract_stores_gates_links_and_audits'
) + $controls

$docTerms = @(
    'Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact',
    'Permission-gate sensitive security fields',
    'Link security requirements to pickup instructions',
    'Audit security requirement changes',
    'shipper_facility_security_update',
    'shipper_facility_security_permission_denied',
    'shipper_facility_security_pickup_instruction_link_missing',
    'shipper_facility_security_access_required',
    'shipper_facility_security_audit_failed',
    'scripts/shippers-facility-security-check.ps1',
    'Shippers facility security requirements contract passed.'
) + $controls

$routeTerms = @(
    'Shipper facility security requirements are documented in `docs/shippers-facility-security-requirements.md`',
    'scripts/shippers-facility-security-check.ps1',
    'ShipperFacilitySecurityRequirementPolicy',
    'ShipperFacilitySecurityRequirement',
    'shipper_facility_security_requirement_policies',
    'shipper_facility_security_rows',
    'shipper_facility_security_sensitive_value',
    'Store guard shack process, gate code reference, badge requirement, seal requirement, escort requirement, restricted entrance, and security contact',
    'Permission-gate sensitive security fields',
    'Link security requirements to pickup instructions',
    'Audit security requirement changes',
    'Shippers facility security requirements contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper facility security source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper facility security documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper facility security route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper facility security requirements are documented[\s\S]*?This facility security requirements pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper facility security route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper facility security route inventory entry: $route"
    }
}

Write-Output 'Shippers facility security requirements contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
