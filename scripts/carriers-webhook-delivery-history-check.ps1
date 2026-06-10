$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-webhook-delivery-history.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_webhook_delivery_history_store',
    'carrier_webhook_delivery_task_link',
    'carrier_webhook_delivery_payload_redaction',
    'carrier_webhook_delivery_retry_control',
    'carrier_webhook_delivery_suppression_control',
    'carrier_webhook_delivery_audit'
)

$sourceTerms = @(
    'CarrierWebhookDeliveryPolicy',
    'CarrierWebhookDelivery',
    'carrier_webhook_delivery_policies',
    'carrier_webhook_delivery_rows',
    'carrier_webhook_delivery_payload_display',
    'carrier_webhook_delivery_retry_eligible',
    'delivery_key',
    'attempt_number',
    'delivery_status',
    'response_code',
    'retry_count',
    'failure_reason',
    'task_id',
    'payload_hash',
    'payload_redacted',
    'suppression_state',
    'next_retry_at',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_webhook_delivery_history_contract_tracks_redacts_and_controls'
) + $controls

$docTerms = @(
    'Carrier Webhook Delivery History',
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls',
    'carrier_webhook_deliveries_query_failed',
    'carrier_webhook_delivery_task_link_missing',
    'carrier_webhook_delivery_payload_forbidden',
    'carrier_webhook_delivery_retry_failed',
    'carrier_webhook_delivery_suppression_failed',
    'carrier_webhook_delivery_audit_failed',
    'scripts/carriers-webhook-delivery-history-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier webhook delivery history is documented in `docs/carriers-webhook-delivery-history.md`',
    'scripts/carriers-webhook-delivery-history-check.ps1',
    'CarrierWebhookDeliveryPolicy',
    'carrier_webhook_delivery_policies',
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier webhook delivery source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier webhook delivery documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier webhook delivery route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier webhook delivery history is documented[\s\S]*?This webhook delivery history pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier webhook delivery history route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier webhook delivery route inventory entry: $route" } }

Write-Output "Carriers webhook delivery history contract passed; route_count=$($carrierRoutes.Count)"
