$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-final-production-ready.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_production_ready_complete_checklist',
    'carrier_production_ready_required_evidence',
    'carrier_production_ready_release_block',
    'carrier_production_ready_final_signoff_store',
    'carrier_production_ready_route_impact'
)

$areas = @(
    'implemented routes',
    'tests and QA',
    'migrations and rollback',
    'permissions, audit, and privacy',
    'monitoring and observability',
    'fraud/payment review',
    'operations and signoff'
)

$evidence = @(
    'implemented routes',
    'tests',
    'migrations',
    'route docs',
    'permissions',
    'audit',
    'monitoring',
    'rollback',
    'fraud/payment review',
    'privacy review',
    'QA',
    'signoff',
    'no demo data',
    'Store final signoff evidence',
    'Block production release until every required item is complete'
)

$sourceTerms = @(
    'CarrierProductionReadyPolicy',
    'CarrierProductionReadyChecklistItem',
    'carrier_production_ready_policies',
    'carrier_production_ready_checklist',
    'carrier_production_ready_rows',
    'carrier_production_ready_item_blocks_release',
    'carrier_production_ready_contract_defines_final_gate_evidence_blockers_and_signoff',
    'readiness_key',
    'readiness_area',
    'required_evidence',
    'acceptance_rule',
    'release_blocker',
    'signoff_evidence',
    'owner_label',
    'route_impact',
    'carrier_production_ready_checklist_incomplete',
    'carrier_production_ready_evidence_missing',
    'carrier_production_ready_release_blocked',
    'carrier_production_ready_signoff_missing',
    'carrier_production_ready_route_impact_missing'
) + $controls + $areas + $evidence

$docTerms = @(
    'Carrier Final Definition Of Production Ready',
    'Define the complete production-ready checklist for the Carriers tab',
    'Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, fraud/payment review, privacy review, QA, signoff, and no demo data',
    'Block production release until every required item is complete',
    'Store final signoff evidence',
    'carrier_production_ready_checklist_incomplete',
    'carrier_production_ready_evidence_missing',
    'carrier_production_ready_release_blocked',
    'carrier_production_ready_signoff_missing',
    'carrier_production_ready_route_impact_missing',
    'scripts/carriers-production-ready-check.ps1'
) + $controls + $areas + $evidence

$routeTerms = @(
    'Carrier final definition of production ready is documented in `docs/carriers-final-production-ready.md`',
    'scripts/carriers-production-ready-check.ps1',
    'CarrierProductionReadyPolicy',
    'carrier_production_ready_policies',
    'Define the complete production-ready checklist for the Carriers tab',
    'Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, fraud/payment review, privacy review, QA, signoff, and no demo data',
    'Block production release until every required item is complete',
    'Store final signoff evidence'
) + $controls + $areas + $evidence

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier production-ready source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier production-ready documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier production-ready route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier final definition of production ready is documented[\s\S]*?This final production-ready pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier production-ready route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier production-ready route inventory entry: $route" } }

Write-Output "Carriers production-ready contract passed; route_count=$($carrierRoutes.Count)"
