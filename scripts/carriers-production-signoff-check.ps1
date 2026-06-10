$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-production-signoff-checklist.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_production_signoff_required_roles',
    'carrier_production_signoff_evidence_packet',
    'carrier_production_signoff_evidence_store',
    'carrier_production_signoff_release_block',
    'carrier_production_signoff_route_impact'
)

$roles = @(
    'engineering signoff',
    'operations signoff',
    'compliance signoff',
    'accounting signoff',
    'claims signoff',
    'carrier sales signoff',
    'QA signoff',
    'DevOps signoff'
)

$evidence = @(
    'tests',
    'route docs',
    'migrations',
    'smoke checks',
    'monitoring',
    'audit',
    'permissions',
    'rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete'
)

$sourceTerms = @(
    'CarrierProductionSignoffPolicy',
    'CarrierProductionSignoffChecklistItem',
    'carrier_production_signoff_policies',
    'carrier_production_signoff_checklist',
    'carrier_production_signoff_rows',
    'carrier_production_signoff_blocks_release',
    'carrier_production_signoff_contract_requires_roles_evidence_storage_and_release_block',
    'signoff_key',
    'signoff_role',
    'accountable_owner',
    'required_when',
    'required_evidence',
    'stores_evidence',
    'release_blocker',
    'route_impact',
    'stable_error',
    'audit_operation',
    'carrier_production_signoff_missing',
    'carrier_production_signoff_evidence_missing',
    'carrier_production_signoff_store_missing',
    'carrier_production_signoff_incomplete',
    'carrier_production_signoff_route_impact_missing'
) + $controls + $roles + $evidence

$docTerms = @(
    'Carrier Production Signoff Checklist',
    'Require engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete',
    'carrier_production_signoff_missing',
    'carrier_production_signoff_evidence_missing',
    'carrier_production_signoff_store_missing',
    'carrier_production_signoff_incomplete',
    'carrier_production_signoff_route_impact_missing',
    'scripts/carriers-production-signoff-check.ps1'
) + $controls + $roles + $evidence

$routeTerms = @(
    'Carrier production signoff checklist is documented in `docs/carriers-production-signoff-checklist.md`',
    'scripts/carriers-production-signoff-check.ps1',
    'CarrierProductionSignoffPolicy',
    'carrier_production_signoff_policies',
    'Require engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete'
) + $controls + $roles + $evidence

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier production signoff source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier production signoff documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier production signoff route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier production signoff checklist is documented[\s\S]*?This production signoff pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier production signoff route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier production signoff route inventory entry: $route" } }

Write-Output "Carriers production signoff contract passed; route_count=$($carrierRoutes.Count)"
