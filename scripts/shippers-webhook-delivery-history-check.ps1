$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-webhook-delivery-history.md'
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
    'shipper_webhook_delivery_history_store',
    'shipper_webhook_delivery_task_link',
    'shipper_webhook_delivery_payload_redaction',
    'shipper_webhook_delivery_retry_control',
    'shipper_webhook_delivery_audit'
)

$terms = @(
    'ShipperWebhookDeliveryPolicy',
    'ShipperWebhookDelivery',
    'shipper_webhook_delivery_policies',
    'shipper_webhook_delivery_rows',
    'shipper_webhook_delivery_payload_display',
    'shipper_webhook_delivery_retry_eligible',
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
    'shipper_webhook_delivery_history_contract_tracks_redacts_retries_and_audits'
) + $controls

$docTerms = @(
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls',
    'shipper_webhook_deliveries_query_failed',
    'shipper_webhook_delivery_task_link_missing',
    'shipper_webhook_delivery_payload_forbidden',
    'shipper_webhook_delivery_retry_failed',
    'shipper_webhook_delivery_suppression_failed',
    'shipper_webhook_delivery_audit_failed',
    'scripts/shippers-webhook-delivery-history-check.ps1',
    'Shippers webhook delivery history contract passed.'
) + $controls

$routeTerms = @(
    'Shipper webhook delivery history is documented in `docs/shippers-webhook-delivery-history.md`',
    'scripts/shippers-webhook-delivery-history-check.ps1',
    'ShipperWebhookDeliveryPolicy',
    'ShipperWebhookDelivery',
    'shipper_webhook_delivery_policies',
    'shipper_webhook_delivery_rows',
    'shipper_webhook_delivery_payload_display',
    'shipper_webhook_delivery_retry_eligible',
    'Track webhook delivery attempts, status, response code, retry count, and failure reason',
    'Link failed deliveries to Tasks',
    'Redact payloads unless permissioned',
    'Add retry and suppression controls',
    'Shippers webhook delivery history contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper webhook delivery history source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper webhook delivery history documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper webhook delivery history route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper webhook delivery history is documented[\s\S]*?This webhook delivery history pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper webhook delivery history route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper webhook delivery history route inventory entry: $route"
    }
}

Write-Output 'Shippers webhook delivery history contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
