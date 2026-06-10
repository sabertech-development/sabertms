$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-commodity-restrictions.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_commodity_restriction_store',
    'carrier_commodity_restriction_assignment_decision',
    'carrier_commodity_restriction_customer_link',
    'carrier_commodity_restriction_load_requirement_link',
    'carrier_commodity_restriction_audit'
)

$sourceTerms = @(
    'CarrierCommodityRestrictionPolicy',
    'CarrierCommodityRestriction',
    'carrier_commodity_restriction_policies',
    'carrier_commodity_restriction_decision',
    'carrier_commodity_restriction_rows',
    'commodity_name',
    'restriction_type',
    'handling_notes',
    'required_approvals',
    'customer_requirement_link',
    'load_requirement_link',
    'assignment_decision',
    'stable_error',
    'audit_operation',
    'carrier_commodity_restrictions_contract_stores_blocks_warns_links_and_audits'
) + $controls

$docTerms = @(
    'Carrier Commodity Restrictions',
    'Store prohibited commodities, restricted commodities, handling notes, and required approvals',
    'Block or warn during carrier assignment',
    'Link commodity restrictions to customer and load requirements',
    'Audit commodity restriction decisions',
    'carrier_commodity_restriction_blocked',
    'carrier_commodity_restriction_warning_required',
    'carrier_commodity_restriction_approval_required',
    'carrier_commodity_restriction_audit_failed',
    'scripts/carriers-commodity-restrictions-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier commodity restrictions are documented in `docs/carriers-commodity-restrictions.md`',
    'scripts/carriers-commodity-restrictions-check.ps1',
    'CarrierCommodityRestrictionPolicy',
    'carrier_commodity_restriction_policies',
    'Store prohibited commodities, restricted commodities, handling notes, and required approvals',
    'Block or warn during carrier assignment',
    'Link commodity restrictions to customer and load requirements',
    'Audit commodity restriction decisions'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier commodity source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier commodity documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier commodity route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier commodity restrictions are documented[\s\S]*?This commodity restrictions pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier commodity route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier commodity route inventory entry: $route" } }

Write-Output "Carriers commodity restrictions contract passed; route_count=$($carrierRoutes.Count)"
