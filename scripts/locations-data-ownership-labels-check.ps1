$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-data-ownership-labels.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_data_ownership_section_labels',
    'location_data_ownership_accountable_owner',
    'location_data_ownership_task_approval_routing',
    'location_data_ownership_data_quality_audit',
    'location_data_ownership_inspector_visibility',
    'location_data_ownership_route_impact'
)

$Sections = @(
    'profile',
    'contacts',
    'hours',
    'appointment rules',
    'access rules',
    'geofence',
    'customer links',
    'carrier links',
    'accountable owner group',
    'tasks',
    'approvals',
    'data quality issues',
    'audit',
    'inspector',
    'owner routing'
)

$Terms = @(
    'LocationDataOwnershipLabelPolicy',
    'LocationDataOwnershipLabel',
    'location_data_ownership_label_policies',
    'location_data_ownership_labels',
    'location_data_ownership_label_rows',
    'location_data_ownership_label_has_required_controls',
    'location_data_ownership_label_routes_to_owner',
    'label_key',
    'location_section',
    'accountable_owner_group',
    'task_routing',
    'approval_routing',
    'data_quality_routing',
    'audit_scope',
    'inspector_visibility',
    'route_impact',
    'location_data_ownership_label_missing',
    'location_data_ownership_accountable_owner_missing',
    'location_data_ownership_task_approval_route_missing',
    'location_data_ownership_data_quality_audit_missing',
    'location_data_ownership_inspector_missing',
    'location_data_ownership_route_impact_missing',
    'docs/locations-data-ownership-labels.md',
    'scripts/locations-data-ownership-labels-check.ps1',
    'Locations data ownership labels contract passed.'
) + $Controls + $Sections

$TaskPhrases = @(
    'Label each location section with accountable owner group',
    'Use ownership labels in tasks, approvals, data quality issues, and audit',
    'Show ownership in the inspector',
    'Add tests for owner routing'
)

$DocTerms = @(
    'Location Data Ownership Labels',
    'LocationDataOwnershipLabelPolicy',
    'LocationDataOwnershipLabel',
    'location_data_ownership_label_policies',
    'location_data_ownership_labels',
    'location_data_ownership_label_rows'
) + $Terms + $TaskPhrases

$RouteTerms = @(
    'Location data ownership labels are documented in `docs/locations-data-ownership-labels.md`',
    'scripts/locations-data-ownership-labels-check.ps1',
    'LocationDataOwnershipLabelPolicy',
    'location_data_ownership_label_policies',
    'LocationDataOwnershipLabel',
    'location_data_ownership_labels',
    'location_data_ownership_label_rows'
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

foreach ($Term in $Terms) { if (-not $Source.Contains($Term)) { throw "Missing Location data ownership label source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location data ownership label documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location data ownership label route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location data ownership labels are documented[\s\S]*?This location data ownership labels pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location data ownership labels route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location data ownership label route inventory entry: $Route" }
}

Write-Output "Locations data ownership labels contract passed; route_count=$($LocationRoutes.Count)"
