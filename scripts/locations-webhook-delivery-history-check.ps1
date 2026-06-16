$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-webhook-delivery-history.md'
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
    'location_webhook_delivery_attempts',
    'location_webhook_delivery_failed_task_link',
    'location_webhook_delivery_payload_redaction',
    'location_webhook_delivery_retry_controls',
    'location_webhook_delivery_suppression_controls',
    'location_webhook_delivery_history_tests'
)

$StableErrors = @(
    'location_webhook_delivery_attempts_unavailable',
    'location_webhook_delivery_task_link_required',
    'location_webhook_delivery_payload_redaction_required',
    'location_webhook_delivery_retry_control_required',
    'location_webhook_delivery_suppression_control_required',
    'location_webhook_delivery_history_test_failed'
)

$SourceTerms = @(
    'LocationWebhookDeliveryHistoryPolicy',
    'LocationWebhookDeliveryHistoryEntry',
    'location_webhook_delivery_history_policies',
    'location_webhook_delivery_failed',
    'location_webhook_delivery_links_failed_to_tasks',
    'location_webhook_delivery_payload_value',
    'location_webhook_delivery_retry_control_enabled',
    'location_webhook_delivery_suppression_control_present',
    'location_webhook_delivery_history_rows',
    'delivery_attempts',
    'response_code',
    'retry_count',
    'failure_reason',
    'failed_delivery_task_link',
    'payload',
    'retry_enabled',
    'suppression_key',
    'location_webhook_delivery_history_contract_tracks_redacts_retries_and_routes'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Webhook Delivery History',
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls',
    'scripts/locations-webhook-delivery-history-check.ps1',
    'Locations webhook delivery history contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location webhook delivery history is documented in `docs/locations-webhook-delivery-history.md`',
    'scripts/locations-webhook-delivery-history-check.ps1',
    'LocationWebhookDeliveryHistoryPolicy',
    'LocationWebhookDeliveryHistoryEntry',
    'location_webhook_delivery_history_policies',
    'location_webhook_delivery_failed',
    'location_webhook_delivery_links_failed_to_tasks',
    'location_webhook_delivery_payload_value',
    'location_webhook_delivery_retry_control_enabled',
    'location_webhook_delivery_suppression_control_present',
    'location_webhook_delivery_history_rows',
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls',
    'Locations webhook delivery history contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location webhook delivery source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location webhook delivery documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location webhook delivery route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location webhook delivery history is documented[\s\S]*?This location webhook delivery history pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location webhook delivery history route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location webhook delivery history route inventory entry: $Route"
    }
}

Write-Output "Locations webhook delivery history contract passed; route_count=$($LocationRoutes.Count)"
