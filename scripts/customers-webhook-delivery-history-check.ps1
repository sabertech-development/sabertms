Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param([string]$Path, [string]$Needle, [string]$Label)
    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0215_customer_webhook_delivery_history.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$apiRoutes = 'apiroutes.md'
$featureDoc = 'docs/customers-webhook-delivery-history.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $apiRoutes, $featureDoc, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required artifact: $path" }
}

foreach ($needle in @(
    '/:id/webhook-deliveries',
    '/:id/webhook-deliveries/:delivery_id/retry',
    '/:id/webhook-deliveries/:delivery_id/suppress',
    'get_customer_webhook_deliveries',
    'retry_customer_webhook_delivery',
    'suppress_customer_webhook_delivery',
    'CustomerWebhookDeliveryRecord',
    'CustomerWebhookDeliveryActionRequest',
    'CustomerWebhookDeliveryHistoryResponse',
    'fetch_customer_webhook_deliveries',
    'mark_customer_webhook_delivery_retry',
    'mark_customer_webhook_delivery_suppressed',
    'redact_customer_webhook_delivery_payloads',
    'write_customer_webhook_delivery_action_audit',
    'customer_webhook_delivery_action_audit_event',
    'customer_webhook_delivery_retry',
    'customer_webhook_delivery_suppressed',
    'CUSTOMER_WEBHOOK_PAYLOAD_PERMISSION',
    'customer_webhook_deliveries_query_failed',
    'customer_webhook_delivery_retry_failed',
    'customer_webhook_delivery_suppression_failed',
    'customer_webhook_delivery_audit_failed',
    'missing_customer_webhook_delivery_reason',
    'customer_webhook_delivery_payload_redacted',
    'attempt_number',
    'response_code',
    'retry_count',
    'failure_reason',
    'task_id',
    'payload_redacted'
)) { Assert-Contains $backend $needle 'backend webhook delivery history contract' }

foreach ($needle in @(
    'create table if not exists customer_webhook_deliveries',
    'subscription_id uuid references customer_api_subscriptions(id)',
    'attempt_number integer not null',
    'delivery_status text not null',
    'response_code integer',
    'retry_count integer not null default 0',
    'failure_reason text',
    'task_id uuid references tasks(id)',
    'payload jsonb',
    'customer_webhook_deliveries_status_check',
    'idx_customer_webhook_deliveries_customer',
    'idx_customer_webhook_deliveries_subscription',
    'idx_customer_webhook_deliveries_status',
    'idx_customer_webhook_deliveries_task'
)) { Assert-Contains $migration $needle 'migration webhook delivery history contract' }

foreach ($needle in @(
    'webhook_deliveries',
    'CustomerWebhookDeliveryRecord',
    'customer_webhook_deliveries_table_rows',
    'Webhook Deliveries',
    'customer_webhook_delivery_state_label',
    'customer_webhook_delivery_retry_failed',
    'payload_redacted'
)) { Assert-Contains $frontend $needle 'frontend webhook delivery history contract' }

foreach ($path in @($routeDocs, $apiRoutes, $featureDoc)) {
    foreach ($needle in @(
        'webhook-deliveries',
        'customer_webhook_deliveries',
        'delivery attempts',
        'response code',
        'retry count',
        'failure reason',
        'Link failed deliveries to Tasks',
        'Redact payloads unless permissioned',
        'retry',
        'suppression',
        'customer_webhook_delivery_retry'
    )) { Assert-Contains $path $needle 'documentation webhook delivery history contract' }
}

Assert-Contains $rollback '0215_customer_webhook_delivery_history.sql' 'rollback classification'
Assert-Contains $manifest '0215_customer_webhook_delivery_history.sql' 'migration manifest'

Write-Output 'Customers webhook delivery history contract passed.'
