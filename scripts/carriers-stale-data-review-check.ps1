$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-stale-data-review-cycle.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_stale_data_review_policy_window',
    'carrier_stale_data_review_owner_routing',
    'carrier_stale_data_review_completion_tracking',
    'carrier_stale_data_review_next_review_date',
    'carrier_stale_data_review_audit_outcomes',
    'carrier_stale_data_review_route_impact'
)

$sections = @(
    'profile',
    'contacts',
    'compliance',
    'insurance',
    'lanes',
    'equipment',
    'payment profile',
    'onboarding'
)

$sourceTerms = @(
    'CarrierStaleDataReviewPolicy',
    'CarrierStaleDataReviewSection',
    'carrier_stale_data_review_policies',
    'carrier_stale_data_review_sections',
    'carrier_stale_data_review_rows',
    'carrier_stale_data_review_section_blocks_release',
    'carrier_stale_data_review_contract_covers_policy_windows_owner_routing_completion_next_review_and_audit',
    'section_key',
    'carrier_section',
    'policy_window',
    'stale_when',
    'owner_route',
    'completion_evidence',
    'next_review_rule',
    'audit_outcome',
    'production_blocker',
    'route_impact',
    'carrier_stale_data_review_policy_missing',
    'carrier_stale_data_review_owner_missing',
    'carrier_stale_data_review_completion_missing',
    'carrier_stale_data_review_next_date_missing',
    'carrier_stale_data_review_audit_missing',
    'carrier_stale_data_review_route_impact_missing'
) + $controls + $sections

$docTerms = @(
    'Carrier Stale Data Review Cycle',
    'Flag carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy',
    'Route stale data reviews to carrier owners',
    'Track review completion and next review date',
    'Audit review outcomes',
    'carrier_stale_data_review_policy_missing',
    'carrier_stale_data_review_owner_missing',
    'carrier_stale_data_review_completion_missing',
    'carrier_stale_data_review_next_date_missing',
    'carrier_stale_data_review_audit_missing',
    'carrier_stale_data_review_route_impact_missing',
    'scripts/carriers-stale-data-review-check.ps1'
) + $controls + $sections

$routeTerms = @(
    'Carrier stale data review cycle is documented in `docs/carriers-stale-data-review-cycle.md`',
    'scripts/carriers-stale-data-review-check.ps1',
    'CarrierStaleDataReviewPolicy',
    'carrier_stale_data_review_policies',
    'Flag carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy',
    'Route stale data reviews to carrier owners',
    'Track review completion and next review date',
    'Audit review outcomes'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier stale data review source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier stale data review documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier stale data review route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier stale data review cycle is documented[\s\S]*?This stale data review cycle pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier stale data review route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier stale data review route inventory entry: $route" } }

Write-Output "Carriers stale data review contract passed; route_count=$($carrierRoutes.Count)"
