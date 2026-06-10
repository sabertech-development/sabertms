$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-migration-risk-classification.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_migration_risk_classification',
    'carrier_migration_destructive_change_review',
    'carrier_migration_backfill_tenant_isolation',
    'carrier_migration_data_loss_review',
    'carrier_migration_rollback_forward_fix_path',
    'carrier_migration_high_risk_verification',
    'carrier_migration_route_impact'
)

$sourceTerms = @(
    'CarrierMigrationRiskPolicy',
    'CarrierMigrationRiskProfile',
    'carrier_migration_risk_policies',
    'carrier_migration_risk_profile_rows',
    'carrier_migration_requires_extra_verification',
    'carrier_migration_risk_classification_contract_classifies_routes_and_high_risk_verification',
    'risk_level',
    'destructive_changes',
    'backfill_required',
    'tenant_isolation_risk',
    'data_loss_risk',
    'rollback_or_forward_fix_path',
    'extra_verification',
    'route_impact',
    'stable_error',
    'audit_operation'
) + $controls

$docTerms = @(
    'Carrier Migration Risk Classification',
    'Classify carrier migrations as low, medium, or high risk',
    'Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path',
    'Require extra verification for high-risk migrations',
    'Document route impact',
    'carrier_migration_risk_classification_missing',
    'carrier_migration_destructive_change_unreviewed',
    'carrier_migration_tenant_isolation_unverified',
    'carrier_migration_data_loss_unreviewed',
    'carrier_migration_rollback_path_missing',
    'carrier_migration_high_risk_verification_missing',
    'carrier_migration_route_impact_missing',
    'scripts/carriers-migration-risk-classification-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier migration risk classification is documented in `docs/carriers-migration-risk-classification.md`',
    'scripts/carriers-migration-risk-classification-check.ps1',
    'CarrierMigrationRiskPolicy',
    'carrier_migration_risk_policies',
    'Classify carrier migrations as low, medium, or high risk',
    'Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path',
    'Require extra verification for high-risk migrations',
    'Document route impact'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier migration risk source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier migration risk documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier migration risk route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier migration risk classification is documented[\s\S]*?This migration risk classification pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier migration risk classification route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier migration risk route inventory entry: $route" } }

Write-Output "Carriers migration risk classification contract passed; route_count=$($carrierRoutes.Count)"
