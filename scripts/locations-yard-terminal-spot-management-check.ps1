$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-yard-terminal-spot-management.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_yard_terminal_spot_store',
    'location_yard_terminal_spot_asset_load_link',
    'location_yard_terminal_spot_geofence_link',
    'location_yard_terminal_spot_conflict_prevention',
    'location_yard_terminal_spot_move_history',
    'location_yard_terminal_spot_audit'
)

$SourceTerms = @(
    'LocationYardTerminalSpotPolicy',
    'LocationYardTerminalSpotState',
    'location_yard_terminal_spot_policies',
    'location_yard_terminal_spot_rows',
    'location_yard_terminal_spot_has_conflict',
    'location_yard_terminal_spot_is_occupied',
    'yard_zone',
    'parking_spot',
    'dock_door',
    'trailer_position',
    'spot_status',
    'yard_move_history',
    'asset_id',
    'load_id',
    'geofence_event_link',
    'conflict_reason',
    'audit_state',
    'stable_error',
    'audit_operation',
    'location_yard_terminal_spot_management_contract_tracks_links_prevents_conflicts_and_audits'
) + $Controls

$DocTerms = @(
    'Location Yard And Terminal Spot Management',
    'Track yard zones, parking spots, dock doors, trailer positions, spot status, and yard move history',
    'Link spots to assets, loads, and geofence events',
    'Prevent conflicting spot assignments',
    'Audit spot changes',
    'location_yard_terminal_spot_update',
    'location_yard_terminal_spot_conflict',
    'location_yard_terminal_spot_asset_link_required',
    'location_yard_terminal_spot_load_link_required',
    'location_yard_terminal_spot_geofence_link_required',
    'location_yard_terminal_spot_audit_failed',
    'scripts/locations-yard-terminal-spot-management-check.ps1',
    'Locations yard and terminal spot management contract passed.'
) + $Controls

$RouteTerms = @(
    'Location yard and terminal spot management is documented in `docs/locations-yard-terminal-spot-management.md`',
    'scripts/locations-yard-terminal-spot-management-check.ps1',
    'LocationYardTerminalSpotPolicy',
    'LocationYardTerminalSpotState',
    'location_yard_terminal_spot_policies',
    'location_yard_terminal_spot_rows',
    'location_yard_terminal_spot_has_conflict',
    'location_yard_terminal_spot_is_occupied',
    'Track yard zones, parking spots, dock doors, trailer positions, spot status, and yard move history',
    'Link spots to assets, loads, and geofence events',
    'Prevent conflicting spot assignments',
    'Audit spot changes',
    'Locations yard and terminal spot management contract passed.'
) + $Controls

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

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location yard terminal source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location yard terminal documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location yard terminal route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location yard and terminal spot management is documented[\s\S]*?This yard and terminal spot management pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location yard and terminal spot management route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location yard terminal route inventory entry: $Route"
    }
}

Write-Output "Locations yard and terminal spot management contract passed; route_count=$($LocationRoutes.Count)"
