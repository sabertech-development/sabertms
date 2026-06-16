$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-geocode-provider-integration.md'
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
    'location_geocode_provider_lookup_request',
    'location_geocode_provider_response_contract',
    'location_geocode_provider_failure_response',
    'location_geocode_provider_low_confidence_response',
    'location_geocode_provider_timezone_response',
    'location_geocode_provider_retry_outage_contract'
)

$Fixtures = @(
    'provider_lookup_request_v1',
    'provider_success_response_v1',
    'provider_failure_response_v1',
    'provider_low_confidence_response_v1',
    'provider_timezone_response_v1',
    'provider_outage_retry_v1'
)

$StableErrors = @(
    'location_geocode_provider_lookup_failed',
    'location_geocode_provider_response_invalid',
    'location_geocode_provider_failure',
    'location_geocode_low_confidence_review_required',
    'location_geocode_timezone_contract_failed',
    'location_geocode_provider_outage'
)

$SourceTerms = @(
    'LocationGeocodeProviderIntegrationContractPolicy',
    'LocationGeocodeProviderContractFixture',
    'location_geocode_provider_integration_contract_policies',
    'location_geocode_provider_contract_fixtures',
    'location_geocode_provider_fixture_redacts_sensitive_values',
    'location_geocode_provider_fixture_handles_duplicate_retry_and_outage',
    'location_geocode_provider_contract_fixture_rows',
    'location_geocode_provider_integration_contract_fixtures_cover_redaction_retry_and_outages',
    'lookup request',
    'geocode response',
    'failure response',
    'low-confidence response',
    'timezone response',
    'provider outage'
) + $Controls + $Fixtures + $StableErrors

$DocTerms = @(
    'Location Geocode Provider Integration',
    'Test geocode lookup request, geocode response, failure response, low-confidence response, and timezone response contracts',
    'Validate redaction, duplicate handling, retry behavior, and stable errors',
    'Cover provider outage behavior',
    'Document contract fixtures',
    'raw provider payload',
    'duplicate lookup fingerprint',
    'retryable=true',
    'America/Chicago',
    'location_geocode_failures_total',
    'scripts/locations-geocode-provider-integration-check.ps1',
    'Locations geocode provider integration contract passed.'
) + $Controls + $Fixtures + $StableErrors

$RouteTerms = @(
    'Location geocode provider integration is documented in `docs/locations-geocode-provider-integration.md`',
    'scripts/locations-geocode-provider-integration-check.ps1',
    'LocationGeocodeProviderIntegrationContractPolicy',
    'LocationGeocodeProviderContractFixture',
    'location_geocode_provider_integration_contract_policies',
    'location_geocode_provider_contract_fixtures',
    'location_geocode_provider_fixture_redacts_sensitive_values',
    'location_geocode_provider_fixture_handles_duplicate_retry_and_outage',
    'Test geocode lookup request, geocode response, failure response, low-confidence response, and timezone response contracts',
    'Validate redaction, duplicate handling, retry behavior, and stable errors',
    'Cover provider outage behavior',
    'Document contract fixtures',
    'Locations geocode provider integration contract passed.'
) + $Controls + $Fixtures + $StableErrors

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
    if (-not $Source.Contains($Term)) { throw "Missing Location geocode provider source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location geocode provider documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location geocode provider route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location geocode provider integration is documented[\s\S]*?This geocode provider integration pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location geocode provider integration route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location geocode provider route inventory entry: $Route"
    }
}

Write-Output "Locations geocode provider integration contract passed; route_count=$($LocationRoutes.Count)"
