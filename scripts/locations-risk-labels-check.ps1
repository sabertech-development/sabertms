$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-risk-labels.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_risk_label_task_catalog',
    'location_risk_label_high_risk_verification',
    'location_risk_label_release_blockers',
    'location_risk_label_acceptance',
    'location_risk_label_route_coverage'
)

$StableErrors = @(
    'location_risk_label_required',
    'location_risk_label_high_risk_verification_required',
    'location_risk_label_release_blocker_required',
    'location_risk_label_acceptance_required',
    'location_risk_label_route_coverage_required'
)

$Labels = @('security', 'migration', 'performance', 'external dependency', 'production deploy', 'compliance', 'geocode', 'geofence', 'yard', 'data quality')

$SourceTerms = @(
    'LocationRiskLabelPolicy',
    'LocationRiskLabelAssignment',
    'location_risk_label_policies',
    'location_risk_label_supported',
    'location_risk_label_all_supported',
    'location_risk_label_high_risk',
    'location_risk_label_high_verification_complete',
    'location_risk_label_release_blocker_required',
    'location_risk_label_acceptance_documented',
    'location_risk_label_rows',
    'location_risk_labels_contract_gates_high_risk_acceptance_and_routes'
) + $Controls + $StableErrors + $Labels

$DocTerms = @(
    'Location Risk Labels',
    'Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk',
    'Require extra verification for high-risk labels',
    'Use labels in release blockers',
    'Document risk acceptance',
    'scripts/locations-risk-labels-check.ps1',
    'Locations risk labels contract passed.'
) + $Controls + $StableErrors + $Labels

$RouteTerms = @(
    'Location risk labels is documented in `docs/locations-risk-labels.md`',
    'scripts/locations-risk-labels-check.ps1',
    'LocationRiskLabelPolicy',
    'LocationRiskLabelAssignment',
    'location_risk_label_policies',
    'location_risk_label_supported',
    'location_risk_label_all_supported',
    'location_risk_label_high_risk',
    'location_risk_label_high_verification_complete',
    'location_risk_label_release_blocker_required',
    'location_risk_label_acceptance_documented',
    'location_risk_label_rows',
    'Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk',
    'Require extra verification for high-risk labels',
    'Use labels in release blockers',
    'Document risk acceptance',
    'Locations risk labels contract passed.'
) + $Controls + $StableErrors + $Labels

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location risk labels source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location risk labels documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location risk labels route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location risk labels is documented[\s\S]*?This location risk labels pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location risk labels route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location risk labels route inventory entry: $Route" }
}

Write-Output "Locations risk labels contract passed; route_count=$($LocationRoutes.Count)"
