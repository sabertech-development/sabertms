$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-api-subscriptions.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_api_subscription_event_coverage',
    'shipper_api_subscription_store',
    'shipper_api_subscription_secret_redaction',
    'shipper_api_subscription_delivery_state',
    'shipper_api_subscription_audit'
)

$terms = @(
    'ShipperApiSubscriptionPolicy',
    'ShipperApiSubscription',
    'shipper_api_subscription_policies',
    'shipper_api_subscription_rows',
    'shipper_api_subscription_secret_display',
    'subscription_key',
    'endpoint',
    'event_types',
    'status',
    'owner',
    'last_delivery_state',
    'secret_reference',
    'audit_state',
    'shipper_api_subscriptions_contract_events_redacts_delivery_and_audits'
) + $controls

$docTerms = @(
    'Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes',
    'shipper_api_subscription_update',
    'shipper_api_subscription_event_type_invalid',
    'shipper_api_subscription_secret_forbidden',
    'shipper_api_subscription_delivery_state_invalid',
    'shipper_api_subscription_audit_failed',
    'scripts/shippers-api-subscriptions-check.ps1',
    'Shippers API subscriptions contract passed.'
) + $controls

$routeTerms = @(
    'Shipper API subscriptions are documented in `docs/shippers-api-subscriptions.md`',
    'scripts/shippers-api-subscriptions-check.ps1',
    'ShipperApiSubscriptionPolicy',
    'ShipperApiSubscription',
    'shipper_api_subscription_policies',
    'shipper_api_subscription_rows',
    'shipper_api_subscription_secret_display',
    'Support shipper event subscriptions for profile changes, pickup rule changes, access rule changes, document requirement changes, load defaults, pickup events, and data quality issues',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes',
    'Shippers API subscriptions contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper API subscriptions source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper API subscriptions documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper API subscriptions route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper API subscriptions are documented[\s\S]*?This API subscriptions pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper API subscriptions route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper API subscriptions route inventory entry: $route"
    }
}

Write-Output 'Shippers API subscriptions contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
