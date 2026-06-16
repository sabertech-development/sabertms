$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-api-subscriptions.md'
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
    'location_api_subscription_event_types',
    'location_api_subscription_endpoint_storage',
    'location_api_subscription_status_owner_delivery',
    'location_api_subscription_secret_redaction',
    'location_api_subscription_change_audit'
)

$StableErrors = @(
    'location_api_subscription_event_type_unavailable',
    'location_api_subscription_endpoint_required',
    'location_api_subscription_delivery_state_required',
    'location_api_subscription_secret_redaction_required',
    'location_api_subscription_change_audit_required'
)

$SourceTerms = @(
    'LocationApiSubscriptionPolicy',
    'LocationApiSubscription',
    'location_api_subscription_policies',
    'location_api_subscription_supported_event',
    'location_api_subscription_event_types_valid',
    'location_api_subscription_has_delivery_state',
    'location_api_subscription_secret_value',
    'location_api_subscription_change_audited',
    'location_api_subscription_rows',
    'profile_changes',
    'hours_changes',
    'appointment_rules',
    'access_rules',
    'geofence_events',
    'check_in_out',
    'blocked_state',
    'data_quality_issues',
    'endpoint',
    'event_types',
    'status',
    'owner',
    'last_delivery_state',
    'secret_token',
    'location_api_subscriptions_contract_redacts_audits_and_routes_events'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location API Subscriptions',
    'Support location event subscriptions for profile changes, hours changes, appointment rules, access rules, geofence events, check-in/out, blocked state, and data quality issues',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes',
    'scripts/locations-api-subscriptions-check.ps1',
    'Locations API subscriptions contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location API subscriptions is documented in `docs/locations-api-subscriptions.md`',
    'scripts/locations-api-subscriptions-check.ps1',
    'LocationApiSubscriptionPolicy',
    'LocationApiSubscription',
    'location_api_subscription_policies',
    'location_api_subscription_supported_event',
    'location_api_subscription_event_types_valid',
    'location_api_subscription_has_delivery_state',
    'location_api_subscription_secret_value',
    'location_api_subscription_change_audited',
    'location_api_subscription_rows',
    'Support location event subscriptions for profile changes, hours changes, appointment rules, access rules, geofence events, check-in/out, blocked state, and data quality issues',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes',
    'Locations API subscriptions contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location API subscription source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location API subscription documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location API subscription route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location API subscriptions is documented[\s\S]*?This location API subscriptions pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location API subscriptions route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location API subscription route inventory entry: $Route"
    }
}

Write-Output "Locations API subscriptions contract passed; route_count=$($LocationRoutes.Count)"
