Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param(
        [string]$Path,
        [string]$Needle,
        [string]$Label
    )
    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0214_customer_api_subscriptions.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$apiRoutes = 'apiroutes.md'
$featureDoc = 'docs/customers-api-subscriptions.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $apiRoutes, $featureDoc, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    '/:id/api-subscriptions',
    'get_customer_api_subscriptions',
    'put_customer_api_subscriptions',
    'CustomerApiSubscriptionRecord',
    'CustomerApiSubscriptionRequest',
    'CustomerApiSubscriptionsResponse',
    'validate_customer_api_subscriptions_request',
    'fetch_customer_api_subscriptions',
    'replace_customer_api_subscriptions',
    'redact_customer_api_subscriptions',
    'write_customer_api_subscriptions_audit',
    'customer_api_subscriptions_audit_event',
    'customer_api_subscriptions_update',
    'customer_api_subscriptions_query_failed',
    'customer_api_subscriptions_update_failed',
    'customer_api_subscriptions_audit_failed',
    'missing_customer_api_subscription_endpoint',
    'invalid_customer_api_subscription_event_type',
    'invalid_customer_api_subscription_status',
    'customer_api_subscription_secret_forbidden',
    'customer_api_subscription_secret_redacted',
    'too_many_customer_api_subscriptions',
    'load_update',
    'tracking_update',
    'document',
    'invoice',
    'tender_event',
    'last_delivery_state',
    'endpoint_redacted',
    'secret_ref_redacted'
)) {
    Assert-Contains $backend $needle 'backend API subscriptions contract'
}

foreach ($needle in @(
    'create table if not exists customer_api_subscriptions',
    'endpoint text not null',
    'event_types text[] not null',
    'status text not null',
    'owner_user_id uuid references users(id)',
    'last_delivery_state text',
    'secret_ref text',
    'customer_api_subscriptions_event_types_check',
    'customer_api_subscriptions_status_check',
    'customer_api_subscriptions_secret_ref_check',
    'idx_customer_api_subscriptions_customer',
    'idx_customer_api_subscriptions_status',
    'idx_customer_api_subscriptions_owner'
)) {
    Assert-Contains $migration $needle 'migration API subscriptions contract'
}

foreach ($needle in @(
    'api_subscriptions',
    'CustomerApiSubscriptionRecord',
    'customer_api_subscriptions_table_rows',
    'API Subscriptions',
    'customer_api_subscription_state_label',
    'customer_api_subscriptions_update_failed'
)) {
    Assert-Contains $frontend $needle 'frontend API subscriptions contract'
}

foreach ($path in @($routeDocs, $apiRoutes, $featureDoc)) {
    foreach ($needle in @(
        'api-subscriptions',
        'customer_api_subscriptions',
        'endpoint',
        'event types',
        'status',
        'owner',
        'last delivery state',
        'Redact secrets and tokens',
        'customer_api_subscriptions_update'
    )) {
        Assert-Contains $path $needle 'documentation API subscriptions contract'
    }
}

Assert-Contains $rollback '0214_customer_api_subscriptions.sql' 'rollback classification'
Assert-Contains $manifest '0214_customer_api_subscriptions.sql' 'migration manifest'

Write-Output 'Customers API subscriptions contract passed.'
