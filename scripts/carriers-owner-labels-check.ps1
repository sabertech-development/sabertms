$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-owner-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_owner_label_supported_groups',
    'carrier_owner_label_task_accountability',
    'carrier_owner_label_route_accountability',
    'carrier_owner_label_signoff',
    'carrier_owner_label_change_history',
    'carrier_owner_label_route_impact'
)

$sourceTerms = @(
    'CarrierOwnerLabelPolicy',
    'CarrierOwnerLabel',
    'carrier_owner_label_policies',
    'carrier_owner_label_rows',
    'carrier_owner_label_has_single_accountable_owner',
    'carrier_owner_labels_contract_maps_tasks_routes_signoff_and_changes',
    'owner_key',
    'accountable_owner',
    'supporting_owners',
    'task_scope',
    'route_scope',
    'signoff_required',
    'change_history',
    'route_impact',
    'stable_error',
    'audit_operation',
    'frontend owner',
    'backend owner',
    'middleware owner',
    'database owner',
    'docs owner',
    'QA owner',
    'DevOps owner',
    'operations owner',
    'compliance owner',
    'accounting owner',
    'claims owner',
    'carrier sales owner'
) + $controls

$docTerms = @(
    'Carrier Owner Labels',
    'Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner',
    'Use owner labels for signoff',
    'Keep one accountable owner per production route',
    'Document owner changes',
    'carrier_owner_label_missing',
    'carrier_owner_label_multiple_accountable_owners',
    'carrier_owner_label_signoff_missing',
    'carrier_owner_label_change_history_missing',
    'carrier_owner_label_route_impact_missing',
    'scripts/carriers-owner-labels-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier owner labels are documented in `docs/carriers-owner-labels.md`',
    'scripts/carriers-owner-labels-check.ps1',
    'CarrierOwnerLabelPolicy',
    'carrier_owner_label_policies',
    'Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner',
    'Use owner labels for signoff',
    'Keep one accountable owner per production route',
    'Document owner changes'
) + $controls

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier owner labels source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier owner labels documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier owner labels route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier owner labels are documented[\s\S]*?This owner labels pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier owner labels route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier owner labels route inventory entry: $route" } }

Write-Output "Carriers owner labels contract passed; route_count=$($carrierRoutes.Count)"
