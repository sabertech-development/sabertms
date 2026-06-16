$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-training-support.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_training_support_operator_notes',
    'location_training_support_failure_states',
    'location_training_support_escalation_path',
    'location_training_support_production_focus',
    'location_training_support_rollout_review',
    'location_training_support_route_impact'
)

$Workflows = @(
    'directory',
    'filters',
    'inspector',
    'address validation',
    'contacts',
    'hours',
    'appointment rules',
    'access rules',
    'geofence',
    'linked records',
    'import',
    'export'
)

$StableErrors = @(
    'location_training_support_notes_missing',
    'location_training_support_failure_states_missing',
    'location_training_support_escalation_missing',
    'location_training_support_production_focus_missing',
    'location_training_support_rollout_review_missing',
    'location_training_support_route_impact_missing'
)

$TaskPhrases = @(
    'Document how operators use directory, filters, inspector, address validation, contacts, hours, appointment rules, access rules, geofence, linked records, import, and export',
    'Include common failure states and support escalation path',
    'Keep notes terse and production-focused',
    'Review notes before rollout'
)

$SourceTerms = @(
    'LocationTrainingSupportPolicy',
    'LocationTrainingSupportNote',
    'location_training_support_policies',
    'location_training_support_notes',
    'location_training_support_rows',
    'location_training_support_note_has_required_controls',
    'location_training_support_note_ready_for_rollout',
    'location_training_support_contract_covers_operator_notes_failures_escalation_and_routes',
    'note_key',
    'workflow',
    'operator_steps',
    'common_failure_states',
    'support_escalation_path',
    'production_note',
    'rollout_review',
    'route_impact',
    'Locations training support contract passed.'
) + $Controls + $Workflows + $StableErrors + $TaskPhrases

$DocTerms = @(
    'Location Training And Support',
    'docs/locations-training-support.md',
    'scripts/locations-training-support-check.ps1',
    'LocationTrainingSupportPolicy',
    'LocationTrainingSupportNote',
    'location_training_support_policies',
    'location_training_support_notes',
    'location_training_support_rows',
    'common failure states',
    'support escalation path',
    'terse and production-focused',
    'Locations training support contract passed.'
) + $Controls + $Workflows + $StableErrors + $TaskPhrases

$RouteTerms = @(
    'Location training support is documented in `docs/locations-training-support.md`',
    'scripts/locations-training-support-check.ps1',
    'LocationTrainingSupportPolicy',
    'LocationTrainingSupportNote',
    'location_training_support_policies',
    'location_training_support_notes',
    'location_training_support_rows',
    'location_training_support_note_has_required_controls',
    'location_training_support_note_ready_for_rollout',
    'Locations training support contract passed.'
) + $Controls + $Workflows + $StableErrors + $TaskPhrases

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location training support source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location training support documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location training support route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location training support is documented[\s\S]*?This location training support pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location training support route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location training support route inventory entry: $Route" }
}

Write-Output "Locations training support contract passed; route_count=$($LocationRoutes.Count)"
