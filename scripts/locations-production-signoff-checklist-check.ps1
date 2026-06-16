$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-production-signoff-checklist.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_production_signoff_required_owners',
    'location_production_signoff_readiness_evidence',
    'location_production_signoff_evidence_storage',
    'location_production_signoff_release_block',
    'location_production_signoff_route_coverage'
)

$StableErrors = @(
    'location_production_signoff_owner_required',
    'location_production_signoff_readiness_evidence_required',
    'location_production_signoff_evidence_required',
    'location_production_signoff_release_block_required',
    'location_production_signoff_route_coverage_required'
)

$Owners = @('engineering', 'operations', 'customer operations', 'carrier operations', 'compliance', 'yard', 'QA', 'DevOps')
$Evidence = @('tests', 'route docs', 'migrations', 'smoke checks', 'monitoring', 'audit', 'permissions', 'geocode behavior', 'rollback readiness')

$SourceTerms = @(
    'LocationProductionSignoffPolicy',
    'LocationProductionSignoffChecklist',
    'location_production_signoff_policies',
    'location_production_signoff_required_owner',
    'location_production_signoff_required_evidence',
    'location_production_signoff_owners_complete',
    'location_production_signoff_readiness_complete',
    'location_production_signoff_evidence_stored',
    'location_production_signoff_release_blocked',
    'location_production_signoff_rows',
    'location_production_signoff_checklist_contract_blocks_incomplete_and_routes'
) + $Controls + $StableErrors + $Owners + $Evidence

$DocTerms = @(
    'Location Production Signoff Checklist',
    'Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete',
    'scripts/locations-production-signoff-checklist-check.ps1',
    'Locations production signoff checklist contract passed.'
) + $Controls + $StableErrors + $Owners + $Evidence

$RouteTerms = @(
    'Location production signoff checklist is documented in `docs/locations-production-signoff-checklist.md`',
    'scripts/locations-production-signoff-checklist-check.ps1',
    'LocationProductionSignoffPolicy',
    'LocationProductionSignoffChecklist',
    'location_production_signoff_policies',
    'location_production_signoff_required_owner',
    'location_production_signoff_required_evidence',
    'location_production_signoff_owners_complete',
    'location_production_signoff_readiness_complete',
    'location_production_signoff_evidence_stored',
    'location_production_signoff_release_blocked',
    'location_production_signoff_rows',
    'Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete',
    'Locations production signoff checklist contract passed.'
) + $Controls + $StableErrors + $Owners + $Evidence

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location production signoff source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location production signoff documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location production signoff route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location production signoff checklist is documented[\s\S]*?This location production signoff checklist pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location production signoff checklist route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location production signoff route inventory entry: $Route" }
}

Write-Output "Locations production signoff checklist contract passed; route_count=$($LocationRoutes.Count)"
