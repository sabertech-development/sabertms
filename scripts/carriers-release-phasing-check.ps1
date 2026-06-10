$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-release-phasing.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_release_phase_v1_required_scope',
    'carrier_release_phase_v1_blockers',
    'carrier_release_phase_later_hardening',
    'carrier_release_phase_deferred_scope',
    'carrier_release_phase_task_links',
    'carrier_release_phase_batch_review',
    'carrier_release_phase_route_impact'
)

$sourceTerms = @(
    'CarrierReleasePhasePolicy',
    'CarrierReleasePhase',
    'carrier_release_phase_policies',
    'carrier_release_phase_rows',
    'carrier_release_phase_blocks_production',
    'carrier_release_phasing_contract_defines_v1_blockers_hardening_deferred_and_task_links',
    'phase_key',
    'phase_label',
    'scope_type',
    'required_features',
    'blocker_criteria',
    'task_numbers',
    'review_gate',
    'route_impact',
    'stable_error',
    'audit_operation'
) + $controls

$docTerms = @(
    'Carrier Release Phasing',
    'Define v1 required scope, v1 blockers, later hardening, and deferred scope',
    'Identify which carrier features must ship before production',
    'Link release phases to task numbers',
    'Review release phase before implementation batches',
    'carrier_release_phase_missing',
    'carrier_release_phase_blocker_unresolved',
    'carrier_release_phase_hardening_misclassified',
    'carrier_release_phase_deferred_scope_unapproved',
    'carrier_release_phase_task_link_missing',
    'carrier_release_phase_batch_review_missing',
    'carrier_release_phase_route_impact_missing',
    'scripts/carriers-release-phasing-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier release phasing is documented in `docs/carriers-release-phasing.md`',
    'scripts/carriers-release-phasing-check.ps1',
    'CarrierReleasePhasePolicy',
    'carrier_release_phase_policies',
    'Define v1 required scope, v1 blockers, later hardening, and deferred scope',
    'Identify which carrier features must ship before production',
    'Link release phases to task numbers',
    'Review release phase before implementation batches'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier release phasing source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier release phasing documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier release phasing route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier release phasing is documented[\s\S]*?This release phasing pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier release phasing route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier release phasing route inventory entry: $route" } }

Write-Output "Carriers release phasing contract passed; route_count=$($carrierRoutes.Count)"
