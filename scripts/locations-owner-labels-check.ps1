$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-owner-labels.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_owner_label_task_route_catalog',
    'location_owner_label_signoff',
    'location_owner_label_accountable_owner',
    'location_owner_label_change_history',
    'location_owner_label_route_coverage'
)

$StableErrors = @(
    'location_owner_label_required',
    'location_owner_label_signoff_required',
    'location_owner_label_accountable_owner_required',
    'location_owner_label_change_history_required',
    'location_owner_label_route_coverage_required'
)

$Labels = @('frontend', 'backend', 'middleware', 'database', 'docs', 'QA', 'DevOps', 'operations', 'customer operations', 'carrier operations', 'compliance', 'yard')

$SourceTerms = @(
    'LocationOwnerLabelPolicy',
    'LocationOwnerLabelAssignment',
    'location_owner_label_policies',
    'location_owner_label_supported',
    'location_owner_label_has_signoff',
    'location_owner_label_one_accountable_owner',
    'location_owner_label_changes_documented',
    'location_owner_label_rows',
    'location_owner_labels_contract_gates_signoff_accountability_and_routes'
) + $Controls + $StableErrors + $Labels

$DocTerms = @(
    'Location Owner Labels',
    'Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner',
    'Use owner labels for signoff',
    'Keep one accountable owner per production route',
    'Document owner changes',
    'scripts/locations-owner-labels-check.ps1',
    'Locations owner labels contract passed.'
) + $Controls + $StableErrors + $Labels

$RouteTerms = @(
    'Location owner labels is documented in `docs/locations-owner-labels.md`',
    'scripts/locations-owner-labels-check.ps1',
    'LocationOwnerLabelPolicy',
    'LocationOwnerLabelAssignment',
    'location_owner_label_policies',
    'location_owner_label_supported',
    'location_owner_label_has_signoff',
    'location_owner_label_one_accountable_owner',
    'location_owner_label_changes_documented',
    'location_owner_label_rows',
    'Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner',
    'Use owner labels for signoff',
    'Keep one accountable owner per production route',
    'Document owner changes',
    'Locations owner labels contract passed.'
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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location owner labels source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location owner labels documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location owner labels route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location owner labels is documented[\s\S]*?This location owner labels pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location owner labels route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location owner labels route inventory entry: $Route" }
}

Write-Output "Locations owner labels contract passed; route_count=$($LocationRoutes.Count)"
