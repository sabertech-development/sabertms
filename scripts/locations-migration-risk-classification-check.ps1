$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-migration-risk-classification.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_migration_risk_classification',
    'location_migration_risk_destructive_backfill_tenant_data_loss',
    'location_migration_risk_recovery_path',
    'location_migration_risk_high_risk_verification',
    'location_migration_risk_route_impact'
)

$StableErrors = @(
    'location_migration_risk_classification_required',
    'location_migration_risk_factor_required',
    'location_migration_recovery_path_required',
    'location_migration_high_risk_verification_required',
    'location_migration_route_impact_required'
)

$SourceTerms = @(
    'LocationMigrationRiskPolicy',
    'LocationMigrationRiskAssessment',
    'location_migration_risk_policies',
    'location_migration_risk_classification',
    'location_migration_risk_has_recovery_path',
    'location_migration_risk_high_verification_complete',
    'location_migration_risk_route_impact_documented',
    'location_migration_risk_rows',
    'destructive_changes',
    'backfills',
    'tenant_isolation_risk',
    'data_loss_risk',
    'rollback_path',
    'forward_fix_path',
    'extra_verification',
    'route_impact',
    'location_migration_risk_classification_contract_gates_high_risk_and_routes'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Migration Risk Classification',
    'Classify location migrations as low, medium, or high risk',
    'Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path',
    'Require extra verification for high-risk migrations',
    'Document route impact',
    'scripts/locations-migration-risk-classification-check.ps1',
    'Locations migration risk classification contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location migration risk classification is documented in `docs/locations-migration-risk-classification.md`',
    'scripts/locations-migration-risk-classification-check.ps1',
    'LocationMigrationRiskPolicy',
    'LocationMigrationRiskAssessment',
    'location_migration_risk_policies',
    'location_migration_risk_classification',
    'location_migration_risk_has_recovery_path',
    'location_migration_risk_high_verification_complete',
    'location_migration_risk_route_impact_documented',
    'location_migration_risk_rows',
    'Classify location migrations as low, medium, or high risk',
    'Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path',
    'Require extra verification for high-risk migrations',
    'Document route impact',
    'Locations migration risk classification contract passed.'
) + $Controls + $StableErrors

$LocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

if ($LocationRoutes.Count -ne 51) { throw "Expected 51 Location routes, found $($LocationRoutes.Count)" }

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location migration risk source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location migration risk documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location migration risk route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location migration risk classification is documented[\s\S]*?This location migration risk classification pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location migration risk classification route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location migration risk route inventory entry: $Route" }
}

Write-Output "Locations migration risk classification contract passed; route_count=$($LocationRoutes.Count)"
