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
$migration = 'backend/migrations/0212_customer_portal_impersonation_sessions.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-portal-impersonation.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    '/:id/portal-impersonation/start',
    '/:id/portal-impersonation/:session_id/end',
    'start_customer_portal_impersonation',
    'end_customer_portal_impersonation',
    'CustomerPortalImpersonationSessionRecord',
    'CustomerPortalImpersonationStartRequest',
    'CustomerPortalImpersonationEndRequest',
    'CustomerPortalImpersonationResponse',
    'validate_customer_portal_impersonation_start_request',
    'fetch_customer_portal_impersonation_sessions',
    'insert_customer_portal_impersonation_session',
    'finish_customer_portal_impersonation_session',
    'customer_require_portal_impersonation_permission',
    'write_customer_portal_impersonation_audit',
    'customer_portal_impersonation_audit_event',
    'customer_portal_impersonation_start',
    'customer_portal_impersonation_end',
    'CUSTOMER_PORTAL_IMPERSONATION_PERMISSION',
    'missing_customer_portal_impersonation_reason',
    'missing_customer_portal_impersonation_target_user',
    'customer_portal_impersonation_permission_denied',
    'customer_portal_impersonation_mutation_not_allowed',
    'customer_portal_impersonation_query_failed',
    'customer_portal_impersonation_start_failed',
    'customer_portal_impersonation_end_failed',
    'customer_portal_impersonation_audit_failed',
    'allow_mutation',
    'mutation_allowed',
    'target_portal_user_id',
    'ended_at'
)) {
    Assert-Contains $backend $needle 'backend portal impersonation contract'
}

foreach ($needle in @(
    'create table if not exists customer_portal_impersonation_sessions',
    'customer_id uuid not null references customers(id) on delete cascade',
    'target_portal_user_id uuid not null references customer_portal_users(id) on delete cascade',
    'actor_user_id uuid not null references users(id) on delete restrict',
    'customer_portal_impersonation_sessions_state_check',
    'idx_customer_portal_impersonation_sessions_customer',
    'idx_customer_portal_impersonation_sessions_actor',
    'idx_customer_portal_impersonation_sessions_target',
    'idx_customer_portal_impersonation_sessions_open'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'portal_impersonation_sessions',
    'CustomerPortalImpersonationSessionRecord',
    'customer_portal_impersonation_table_rows',
    'Portal Impersonation',
    'customer_portal_impersonation_state_label',
    'customer_portal_impersonation_start_failed'
)) {
    Assert-Contains $frontend $needle 'frontend portal impersonation contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'portal-impersonation',
        'customer_portal_impersonation_sessions',
        'elevated permission',
        'reason',
        'start',
        'end',
        'actor',
        'target user',
        'correlation id',
        'mutation_allowed',
        'customer_portal_impersonation_start'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0212_customer_portal_impersonation_sessions.sql' 'rollback classification'
Assert-Contains $manifest '0212_customer_portal_impersonation_sessions.sql' 'migration manifest'

Write-Output 'Customers portal impersonation contract passed.'
