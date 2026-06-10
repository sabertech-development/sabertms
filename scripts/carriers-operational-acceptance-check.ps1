$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-operational-acceptance-criteria.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_operational_acceptance_role_matrix',
    'carrier_operational_acceptance_allowed_actions',
    'carrier_operational_acceptance_restricted_actions',
    'carrier_operational_acceptance_visible_fields',
    'carrier_operational_acceptance_manual_qa_link',
    'carrier_operational_acceptance_role_signoff',
    'carrier_operational_acceptance_route_impact'
)

$roles = @(
    'dispatcher',
    'carrier sales',
    'compliance',
    'accounting',
    'claims',
    'admin',
    'read-only'
)

$sourceTerms = @(
    'CarrierOperationalAcceptancePolicy',
    'CarrierOperationalAcceptanceRoleCheck',
    'carrier_operational_acceptance_policies',
    'carrier_operational_acceptance_role_checks',
    'carrier_operational_acceptance_rows',
    'carrier_operational_acceptance_role_blocks_release',
    'carrier_operational_acceptance_contract_covers_roles_actions_visible_fields_manual_qa_and_signoff',
    'role_key',
    'operator_role',
    'allowed_actions',
    'restricted_actions',
    'expected_visible_fields',
    'manual_qa_link',
    'signoff_required',
    'production_blocker',
    'route_impact',
    'carrier_operational_acceptance_role_missing',
    'carrier_operational_acceptance_allowed_actions_missing',
    'carrier_operational_acceptance_restricted_actions_missing',
    'carrier_operational_acceptance_visible_fields_missing',
    'carrier_operational_acceptance_manual_qa_missing',
    'carrier_operational_acceptance_signoff_missing',
    'carrier_operational_acceptance_route_impact_missing'
) + $controls + $roles

$docTerms = @(
    'Carrier Operational Acceptance Criteria By Role',
    'Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff',
    'carrier_operational_acceptance_role_missing',
    'carrier_operational_acceptance_allowed_actions_missing',
    'carrier_operational_acceptance_restricted_actions_missing',
    'carrier_operational_acceptance_visible_fields_missing',
    'carrier_operational_acceptance_manual_qa_missing',
    'carrier_operational_acceptance_signoff_missing',
    'carrier_operational_acceptance_route_impact_missing',
    'scripts/carriers-operational-acceptance-check.ps1'
) + $controls + $roles

$routeTerms = @(
    'Carrier operational acceptance criteria by role is documented in `docs/carriers-operational-acceptance-criteria.md`',
    'scripts/carriers-operational-acceptance-check.ps1',
    'CarrierOperationalAcceptancePolicy',
    'carrier_operational_acceptance_policies',
    'Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff'
) + $controls + $roles

$carrierRoutes = @(
    '/carriers','/carriers/:carrier_id','/carriers/:carrier_id/performance',
    'GET /api/carriers','GET /api/carriers/export','POST /api/carriers','POST /api/carriers/import','POST /api/carriers/import/validate',
    'GET /api/carriers/:id','PATCH /api/carriers/:id','GET /api/carriers/:id/contacts','POST /api/carriers/:id/contacts','PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents','POST /api/carriers/:id/documents','GET /api/carriers/:id/compliance','PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance','PUT /api/carriers/:id/insurance','GET /api/carriers/:id/authority','PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes','POST /api/carriers/:id/lanes','PATCH /api/carriers/:id/lanes/:lane_id','GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates','PUT /api/carriers/:id/rates','GET /api/carriers/:id/packet','PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding','POST /api/carriers/:id/onboarding/actions','GET /api/carriers/:id/approval','POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block','POST /api/carriers/:id/block','POST /api/carriers/:id/block/restore','POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history','GET /api/carriers/:id/tender-history','GET /api/carriers/:id/communication-history','GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks','GET /api/carriers/:id/duplicate-candidates','POST /api/carriers/:id/duplicate-review','POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents','PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier operational acceptance source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier operational acceptance documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier operational acceptance route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier operational acceptance criteria by role is documented[\s\S]*?This operational acceptance criteria pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier operational acceptance route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier operational acceptance route inventory entry: $route" } }

Write-Output "Carriers operational acceptance contract passed; route_count=$($carrierRoutes.Count)"
