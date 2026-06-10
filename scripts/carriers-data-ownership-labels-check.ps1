$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-data-ownership-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_data_ownership_section_labels',
    'carrier_data_ownership_task_routing',
    'carrier_data_ownership_approval_routing',
    'carrier_data_ownership_data_quality_routing',
    'carrier_data_ownership_audit_payload',
    'carrier_data_ownership_inspector_visibility',
    'carrier_data_ownership_route_impact'
)

$sections = @(
    'profile',
    'contacts',
    'compliance',
    'insurance',
    'documents',
    'lanes',
    'equipment',
    'performance',
    'rates',
    'payment profile',
    'onboarding',
    'claims and incidents'
)

$sourceTerms = @(
    'CarrierDataOwnershipLabelPolicy',
    'CarrierDataOwnershipLabel',
    'carrier_data_ownership_label_policies',
    'carrier_data_ownership_labels',
    'carrier_data_ownership_rows',
    'carrier_data_ownership_label_routes_work',
    'carrier_data_ownership_contract_covers_section_labels_routing_inspector_and_audit',
    'ownership_key',
    'carrier_section',
    'accountable_owner_group',
    'supporting_owner_groups',
    'task_queue',
    'approval_queue',
    'data_quality_queue',
    'audit_owner_group',
    'inspector_surface',
    'route_impact',
    'carrier_data_ownership_section_missing',
    'carrier_data_ownership_owner_missing',
    'carrier_data_ownership_task_route_missing',
    'carrier_data_ownership_approval_route_missing',
    'carrier_data_ownership_data_quality_route_missing',
    'carrier_data_ownership_audit_missing',
    'carrier_data_ownership_inspector_missing',
    'carrier_data_ownership_route_impact_missing'
) + $controls + $sections

$docTerms = @(
    'Carrier Data Ownership Labels',
    'Label each carrier section with accountable owner group',
    'Use ownership labels in tasks, approvals, data quality issues, and audit',
    'Show ownership in the inspector',
    'Add tests for owner routing',
    'carrier_data_ownership_section_missing',
    'carrier_data_ownership_owner_missing',
    'carrier_data_ownership_task_route_missing',
    'carrier_data_ownership_approval_route_missing',
    'carrier_data_ownership_data_quality_route_missing',
    'carrier_data_ownership_audit_missing',
    'carrier_data_ownership_inspector_missing',
    'carrier_data_ownership_route_impact_missing',
    'scripts/carriers-data-ownership-labels-check.ps1'
) + $controls + $sections

$routeTerms = @(
    'Carrier data ownership labels are documented in `docs/carriers-data-ownership-labels.md`',
    'scripts/carriers-data-ownership-labels-check.ps1',
    'CarrierDataOwnershipLabelPolicy',
    'carrier_data_ownership_label_policies',
    'Label each carrier section with accountable owner group',
    'Use ownership labels in tasks, approvals, data quality issues, and audit',
    'Show ownership in the inspector',
    'Add tests for owner routing'
) + $controls + $sections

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier data ownership source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier data ownership documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier data ownership route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier data ownership labels are documented[\s\S]*?This data ownership labels pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier data ownership route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier data ownership route inventory entry: $route" } }

Write-Output "Carriers data ownership labels contract passed; route_count=$($carrierRoutes.Count)"
