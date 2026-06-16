$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-detention-analytics-by-facility.md'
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
    'location_detention_analytics_average_dwell',
    'location_detention_analytics_frequency',
    'location_detention_analytics_cost_permission',
    'location_detention_analytics_trend',
    'location_detention_analytics_inspector',
    'location_detention_analytics_load_accounting_links'
)

$StableErrors = @(
    'location_detention_average_dwell_unavailable',
    'location_detention_frequency_unavailable',
    'location_detention_cost_permission_required',
    'location_detention_trend_unavailable',
    'location_detention_inspector_unavailable',
    'location_detention_link_required'
)

$SourceTerms = @(
    'LocationDetentionAnalyticsPolicy',
    'LocationDetentionAnalyticsSummary',
    'location_detention_analytics_policies',
    'location_detention_cost_value',
    'location_detention_analytics_linked_to_loads_and_accounting',
    'location_detention_analytics_rows',
    'average_dwell_minutes',
    'detention_frequency',
    'detention_cost_cents',
    'detention_trend',
    'load_link',
    'accounting_link',
    'financial_permission_required',
    'location_detention_analytics_by_facility_contract_calculates_links_and_redacts_financials'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Detention Analytics By Facility',
    'Calculate average dwell, detention frequency, detention cost when permissioned, and trend by location',
    'Show analytics in the location inspector',
    'Link detention records to Loads and Accounting',
    'Permission-gate financial metrics',
    'Restricted',
    'scripts/locations-detention-analytics-by-facility-check.ps1',
    'Locations detention analytics by facility contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location detention analytics by facility is documented in `docs/locations-detention-analytics-by-facility.md`',
    'scripts/locations-detention-analytics-by-facility-check.ps1',
    'LocationDetentionAnalyticsPolicy',
    'LocationDetentionAnalyticsSummary',
    'location_detention_analytics_policies',
    'location_detention_cost_value',
    'location_detention_analytics_linked_to_loads_and_accounting',
    'location_detention_analytics_rows',
    'Calculate average dwell, detention frequency, detention cost when permissioned, and trend by location',
    'Show analytics in the location inspector',
    'Link detention records to Loads and Accounting',
    'Permission-gate financial metrics',
    'Locations detention analytics by facility contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location detention analytics source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location detention analytics documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location detention analytics route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location detention analytics by facility is documented[\s\S]*?This detention analytics by facility pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location detention analytics by facility route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location detention analytics route inventory entry: $Route"
    }
}

Write-Output "Locations detention analytics by facility contract passed; route_count=$($LocationRoutes.Count)"
