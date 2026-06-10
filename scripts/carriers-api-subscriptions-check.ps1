$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-api-subscriptions.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_api_subscription_store',
    'carrier_api_subscription_event_coverage',
    'carrier_api_subscription_secret_redaction',
    'carrier_api_subscription_delivery_state',
    'carrier_api_subscription_audit'
)

$sourceTerms = @(
    'CarrierApiSubscriptionPolicy',
    'CarrierApiSubscription',
    'carrier_api_subscription_policies',
    'carrier_api_subscription_rows',
    'carrier_api_subscription_secret_display',
    'endpoint',
    'event_types',
    'status',
    'owner',
    'last_delivery_state',
    'secret_reference',
    'secret_redacted',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_api_subscriptions_contract_stores_redacts_and_audits'
) + $controls

$docTerms = @(
    'Carrier API Subscriptions',
    'Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes',
    'carrier_api_subscription_update_failed',
    'carrier_api_subscription_event_type_invalid',
    'carrier_api_subscription_secret_forbidden',
    'carrier_api_subscription_delivery_state_invalid',
    'carrier_api_subscription_audit_failed',
    'scripts/carriers-api-subscriptions-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier API subscriptions are documented in `docs/carriers-api-subscriptions.md`',
    'scripts/carriers-api-subscriptions-check.ps1',
    'CarrierApiSubscriptionPolicy',
    'carrier_api_subscription_policies',
    'Support carrier event subscriptions for onboarding, compliance, insurance, documents, assignments, tenders, tracking, claims, and payment profile updates',
    'Store endpoint, event types, status, owner, and last delivery state',
    'Redact subscription secrets',
    'Audit subscription changes'
) + $controls

$carrierRoutes = @(
    '/carriers','/carriers/:carrier_id','/carriers/:carrier_id/performance',
    'GET /api/carriers','GET /api/carriers/export','POST /api/carriers','POST /api/carriers/import','POST /api/carriers/import/validate',
    'GET /api/carriers/:id','PATCH /api/carriers/:id','GET /api/carriers/:id/contacts','POST /api/carriers/:id/contacts','PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents','POST /api/carriers/:id/documents','GET /api/carriers/:id/compliance','PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance','PUT /api/carriers/:id/insurance','GET /api/carriers/:id/authority','PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes','POST /api/carriers/:id/lanes','PATCH /api/carriers/:id/lanes/:lane_id','GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates','PUT /api/carriers/:id/rates','GET /api/carriers/:id/packet','PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding','POST /api/carriers/:id/onboarding/actions','GET /api/carriers/:id/approval','POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block','POST /api/carriers/:id/block','POST /api/carriers/:id/block/restore','POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history','GET /api/carriers/:id/tender-history','GET /api/carriers/:id/communication-history','GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks','GET /api/carriers/:id/duplicate-candidates','POST /api/carriers/:id/duplicate-review','POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents','PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier API subscription source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier API subscription documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier API subscription route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier API subscriptions are documented[\s\S]*?This API subscriptions pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier API subscription route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier API subscription route inventory entry: $route" } }

Write-Output "Carriers API subscriptions contract passed; route_count=$($carrierRoutes.Count)"
