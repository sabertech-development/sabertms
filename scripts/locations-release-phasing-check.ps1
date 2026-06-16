$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-release-phasing.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_release_phase_v1_scope',
    'location_release_phase_production_required_features',
    'location_release_phase_task_links',
    'location_release_phase_batch_review',
    'location_release_phase_route_coverage'
)

$StableErrors = @(
    'location_release_phase_v1_scope_required',
    'location_release_phase_production_features_required',
    'location_release_phase_task_link_required',
    'location_release_phase_batch_review_required',
    'location_release_phase_route_coverage_required'
)

$SourceTerms = @(
    'LocationReleasePhasingPolicy',
    'LocationReleasePhase',
    'location_release_phasing_policies',
    'location_release_phase_has_v1_scope',
    'location_release_phase_ready_for_production',
    'location_release_phase_task_numbers_linked',
    'location_release_phase_reviewed_before_batches',
    'location_release_phase_rows',
    'v1_required_scope',
    'v1_blockers',
    'later_hardening',
    'deferred_scope',
    'production_required_features',
    'linked_task_numbers',
    'reviewed_before_implementation_batches',
    'location_release_phasing_contract_gates_scope_tasks_batches_and_routes'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Release Phasing',
    'Define v1 required scope, v1 blockers, later hardening, and deferred scope',
    'Identify which location features must ship before production',
    'Link release phases to task numbers',
    'Review release phase before implementation batches',
    'scripts/locations-release-phasing-check.ps1',
    'Locations release phasing contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location release phasing is documented in `docs/locations-release-phasing.md`',
    'scripts/locations-release-phasing-check.ps1',
    'LocationReleasePhasingPolicy',
    'LocationReleasePhase',
    'location_release_phasing_policies',
    'location_release_phase_has_v1_scope',
    'location_release_phase_ready_for_production',
    'location_release_phase_task_numbers_linked',
    'location_release_phase_reviewed_before_batches',
    'location_release_phase_rows',
    'Define v1 required scope, v1 blockers, later hardening, and deferred scope',
    'Identify which location features must ship before production',
    'Link release phases to task numbers',
    'Review release phase before implementation batches',
    'Locations release phasing contract passed.'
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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location release phasing source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location release phasing documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location release phasing route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location release phasing is documented[\s\S]*?This location release phasing pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location release phasing route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location release phasing route inventory entry: $Route" }
}

Write-Output "Locations release phasing contract passed; route_count=$($LocationRoutes.Count)"
