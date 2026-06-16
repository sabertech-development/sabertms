$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-stale-data-review.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_stale_data_review_policy',
    'location_stale_data_review_owner_routing',
    'location_stale_data_review_completion_tracking',
    'location_stale_data_review_next_review_date',
    'location_stale_data_review_audit_outcome',
    'location_stale_data_review_route_impact'
)

$Areas = @(
    'profile',
    'contacts',
    'hours',
    'appointment rules',
    'access rules',
    'geofence',
    'customer links',
    'carrier links',
    'reviewed within policy',
    'location owners',
    'review completion',
    'next review date',
    'Audit review outcomes'
)

$Terms = @(
    'LocationStaleDataReviewPolicy',
    'LocationStaleDataReviewCheck',
    'location_stale_data_review_policies',
    'location_stale_data_review_checks',
    'location_stale_data_review_rows',
    'location_stale_data_review_check_has_required_controls',
    'location_stale_data_review_check_tracks_completion',
    'review_key',
    'review_area',
    'review_policy',
    'owner_route',
    'completion_tracking',
    'next_review_date_rule',
    'audit_outcome',
    'route_impact',
    'location_stale_data_review_policy_missing',
    'location_stale_data_review_owner_missing',
    'location_stale_data_review_completion_missing',
    'location_stale_data_review_next_date_missing',
    'location_stale_data_review_audit_missing',
    'location_stale_data_review_route_impact_missing',
    'docs/locations-stale-data-review.md',
    'scripts/locations-stale-data-review-check.ps1',
    'Locations stale data review contract passed.'
) + $Controls + $Areas

$TaskPhrases = @(
    'Flag locations whose profile, contacts, hours, appointment rules, access rules, geofence, customer links, or carrier links have not been reviewed within policy',
    'Route stale data reviews to location owners',
    'Track review completion and next review date',
    'Audit review outcomes'
)

$DocTerms = @(
    'Location Stale Data Review',
    'LocationStaleDataReviewPolicy',
    'LocationStaleDataReviewCheck',
    'location_stale_data_review_policies',
    'location_stale_data_review_checks',
    'location_stale_data_review_rows'
) + $Terms + $TaskPhrases

$RouteTerms = @(
    'Location stale data review is documented in `docs/locations-stale-data-review.md`',
    'scripts/locations-stale-data-review-check.ps1',
    'LocationStaleDataReviewPolicy',
    'location_stale_data_review_policies',
    'LocationStaleDataReviewCheck',
    'location_stale_data_review_checks'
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

foreach ($Term in $Terms) { if (-not $Source.Contains($Term)) { throw "Missing Location stale data review source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location stale data review documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location stale data review route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location stale data review is documented[\s\S]*?This location stale data review pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location stale data review route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location stale data review route inventory entry: $Route" }
}

Write-Output "Locations stale data review contract passed; route_count=$($LocationRoutes.Count)"
