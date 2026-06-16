$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-final-production-ready.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_final_production_ready_checklist',
    'location_final_production_ready_required_scope',
    'location_final_production_ready_release_blocker',
    'location_final_production_ready_signoff_evidence',
    'location_final_production_ready_no_demo_data',
    'location_final_production_ready_route_impact'
)

$Areas = @(
    'implemented routes',
    'tests',
    'migrations',
    'route docs',
    'permissions',
    'audit',
    'monitoring',
    'rollback',
    'geocode behavior',
    'privacy review',
    'QA',
    'signoff',
    'no demo data',
    'complete production-ready checklist',
    'Block production release',
    'Store final signoff evidence'
)

$Terms = @(
    'LocationFinalProductionReadyPolicy',
    'LocationFinalProductionReadyChecklistItem',
    'location_final_production_ready_policies',
    'location_final_production_ready_items',
    'location_final_production_ready_rows',
    'location_final_production_ready_item_has_required_controls',
    'location_final_production_ready_item_blocks_release',
    'ready_key',
    'checklist_area',
    'required_evidence',
    'release_blocker',
    'signoff_evidence',
    'route_impact',
    'location_final_production_ready_checklist_missing',
    'location_final_production_ready_required_scope_missing',
    'location_final_production_ready_release_blocker_missing',
    'location_final_production_ready_signoff_evidence_missing',
    'location_final_production_ready_demo_data_present',
    'location_final_production_ready_route_impact_missing',
    'docs/locations-final-production-ready.md',
    'scripts/locations-final-production-ready-check.ps1',
    'Locations final production ready contract passed.'
) + $Controls + $Areas

$TaskPhrases = @(
    'Define the complete production-ready checklist for the Locations tab',
    'Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, geocode behavior, privacy review, QA, signoff, and no demo data',
    'Block production release until every required item is complete',
    'Store final signoff evidence'
)

$DocTerms = @(
    'Location Final Definition Of Production Ready',
    'LocationFinalProductionReadyPolicy',
    'LocationFinalProductionReadyChecklistItem',
    'location_final_production_ready_policies',
    'location_final_production_ready_items',
    'location_final_production_ready_rows'
) + $Terms + $TaskPhrases

$RouteTerms = @(
    'Location final production ready is documented in `docs/locations-final-production-ready.md`',
    'scripts/locations-final-production-ready-check.ps1',
    'LocationFinalProductionReadyPolicy',
    'location_final_production_ready_policies',
    'LocationFinalProductionReadyChecklistItem',
    'location_final_production_ready_items',
    'location_final_production_ready_rows'
) + $Terms + $TaskPhrases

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

foreach ($Term in $Terms) { if (-not $Source.Contains($Term)) { throw "Missing Location final production ready source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location final production ready documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location final production ready route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location final production ready is documented[\s\S]*?This location final production ready pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location final production ready route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location final production ready route inventory entry: $Route" }
}

Write-Output "Locations final production ready contract passed; route_count=$($LocationRoutes.Count)"
