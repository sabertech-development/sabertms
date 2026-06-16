$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-rollback-validation-checklist.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_rollback_previous_revision_reads',
    'location_rollback_migration_notes',
    'location_rollback_route_smoke_matrix',
    'location_rollback_evidence_store',
    'location_rollback_route_impact'
)

$Checks = @(
    'previous revision read compatibility',
    'migration rollback or forward-fix notes',
    'location list and detail rollback smoke',
    'contacts, hours, appointment, access, geofence, and load history rollback smoke',
    'mutation route rollback safety',
    'import and export rollback smoke'
)

$StableErrors = @(
    'location_rollback_previous_revision_unverified',
    'location_rollback_migration_notes_missing',
    'location_rollback_route_validation_missing',
    'location_rollback_evidence_missing',
    'location_rollback_route_impact_missing'
)

$SourceTerms = @(
    'LocationRollbackValidationPolicy',
    'LocationRollbackValidationCheck',
    'location_rollback_validation_policies',
    'location_rollback_validation_checks',
    'location_rollback_validation_rows',
    'location_rollback_validation_check_blocks_release',
    'location_rollback_validation_contract_covers_previous_revision_migrations_routes_and_evidence',
    'check_key',
    'validation_area',
    'required_evidence',
    'rollback_rule',
    'forward_fix_rule',
    'previous_revision_check',
    'stores_evidence',
    'production_blocker',
    'route_impact'
) + $Controls + $Checks + $StableErrors

$DocTerms = @(
    'Location Rollback Validation Checklist',
    'Verify previous application revision can read location routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify location list, detail, contacts, hours, appointment, access, geofence, and load history routes after rollback',
    'Document rollback validation evidence',
    'scripts/locations-rollback-validation-check.ps1',
    'Locations rollback validation contract passed.'
) + $Controls + $Checks + $StableErrors

$RouteTerms = @(
    'Location rollback validation checklist is documented in `docs/locations-rollback-validation-checklist.md`',
    'scripts/locations-rollback-validation-check.ps1',
    'LocationRollbackValidationPolicy',
    'LocationRollbackValidationCheck',
    'location_rollback_validation_policies',
    'location_rollback_validation_checks',
    'location_rollback_validation_rows',
    'Verify previous application revision can read location routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify location list, detail, contacts, hours, appointment, access, geofence, and load history routes after rollback',
    'Document rollback validation evidence',
    'Locations rollback validation contract passed.'
) + $Controls + $Checks + $StableErrors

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location rollback validation source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location rollback validation documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location rollback validation route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location rollback validation checklist is documented[\s\S]*?This location rollback validation pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location rollback validation route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location rollback validation route inventory entry: $Route" }
}

Write-Output "Locations rollback validation contract passed; route_count=$($LocationRoutes.Count)"
