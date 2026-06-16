$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-map-deep-link-support.md'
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
    'location_map_link_permissioned',
    'location_map_address_deep_link',
    'location_map_coordinate_deep_link',
    'location_map_geofence_deep_link',
    'location_map_link_generation_tests'
)

$StableErrors = @(
    'location_map_link_permission_required',
    'location_map_address_link_unavailable',
    'location_map_coordinate_link_redacted',
    'location_map_geofence_link_redacted',
    'location_map_link_generation_failed'
)

$SourceTerms = @(
    'LocationMapDeepLinkPolicy',
    'LocationMapDeepLink',
    'location_map_deep_link_policies',
    'location_map_deep_link_value',
    'location_map_deep_link_is_redacted',
    'location_map_deep_link_rows',
    'address_link',
    'coordinate_link',
    'geofence_link',
    'requires_precise_coordinate_permission',
    'redaction_state',
    'location_map_deep_link_support_contract_generates_permissioned_and_redacted_links'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Map And Deep-Link Support',
    'Provide map links for permitted users',
    'Support address, coordinate, and geofence deep links',
    'Redact precise coordinate links when permission is missing',
    'Add tests for map link generation',
    'scripts/locations-map-deep-link-support-check.ps1',
    'Locations map and deep-link support contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location map and deep-link support is documented in `docs/locations-map-deep-link-support.md`',
    'scripts/locations-map-deep-link-support-check.ps1',
    'LocationMapDeepLinkPolicy',
    'LocationMapDeepLink',
    'location_map_deep_link_policies',
    'location_map_deep_link_value',
    'location_map_deep_link_is_redacted',
    'location_map_deep_link_rows',
    'Provide map links for permitted users',
    'Support address, coordinate, and geofence deep links',
    'Redact precise coordinate links when permission is missing',
    'Add tests for map link generation',
    'Locations map and deep-link support contract passed.'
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

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location map deep-link source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location map deep-link documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location map deep-link route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location map and deep-link support is documented[\s\S]*?This map and deep-link support pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location map and deep-link support route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location map deep-link route inventory entry: $Route"
    }
}

Write-Output "Locations map and deep-link support contract passed; route_count=$($LocationRoutes.Count)"
