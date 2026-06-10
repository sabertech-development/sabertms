$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-rollback-validation-checklist.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_rollback_previous_revision_reads',
    'carrier_rollback_migration_notes',
    'carrier_rollback_route_smoke_matrix',
    'carrier_rollback_evidence_store',
    'carrier_rollback_route_impact'
)

$checks = @(
    'previous revision read compatibility',
    'migration rollback or forward-fix notes',
    'carrier list and detail rollback smoke',
    'contacts, compliance, insurance, documents, lanes, onboarding, and performance rollback smoke',
    'mutation route rollback safety',
    'import and export rollback smoke'
)

$sourceTerms = @(
    'CarrierRollbackValidationPolicy',
    'CarrierRollbackValidationCheck',
    'carrier_rollback_validation_policies',
    'carrier_rollback_validation_checks',
    'carrier_rollback_validation_rows',
    'carrier_rollback_validation_check_blocks_release',
    'carrier_rollback_validation_contract_covers_previous_revision_migrations_routes_and_evidence',
    'check_key',
    'validation_area',
    'required_evidence',
    'rollback_rule',
    'forward_fix_rule',
    'previous_revision_check',
    'stores_evidence',
    'production_blocker',
    'route_impact',
    'carrier_rollback_previous_revision_unverified',
    'carrier_rollback_migration_notes_missing',
    'carrier_rollback_route_validation_missing',
    'carrier_rollback_evidence_missing',
    'carrier_rollback_route_impact_missing'
) + $controls + $checks

$docTerms = @(
    'Carrier Rollback Validation Checklist',
    'Verify previous application revision can read carrier routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify carrier list, detail, contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback',
    'Document rollback validation evidence',
    'carrier_rollback_previous_revision_unverified',
    'carrier_rollback_migration_notes_missing',
    'carrier_rollback_route_validation_missing',
    'carrier_rollback_evidence_missing',
    'carrier_rollback_route_impact_missing',
    'scripts/carriers-rollback-validation-check.ps1'
) + $controls + $checks

$routeTerms = @(
    'Carrier rollback validation checklist is documented in `docs/carriers-rollback-validation-checklist.md`',
    'scripts/carriers-rollback-validation-check.ps1',
    'CarrierRollbackValidationPolicy',
    'carrier_rollback_validation_policies',
    'Verify previous application revision can read carrier routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify carrier list, detail, contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback',
    'Document rollback validation evidence'
) + $controls + $checks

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier rollback validation source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier rollback validation documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier rollback validation route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier rollback validation checklist is documented[\s\S]*?This rollback validation pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier rollback validation route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier rollback validation route inventory entry: $route" } }

Write-Output "Carriers rollback validation contract passed; route_count=$($carrierRoutes.Count)"
