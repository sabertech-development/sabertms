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
$migration = 'backend/migrations/0208_customer_offboarding_workflows.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-offboarding-workflow.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    '/:id/offboarding',
    'get_customer_offboarding',
    'put_customer_offboarding',
    'CustomerOffboardingWorkflowRecord',
    'CustomerOffboardingWorkflowRequest',
    'CustomerOffboardingWorkflowResponse',
    'CustomerOffboardingBlocker',
    'validate_customer_offboarding_request',
    'fetch_customer_offboarding_workflow',
    'fetch_customer_offboarding_blockers',
    'upsert_customer_offboarding_workflow',
    'disable_customer_portal_access_for_offboarding',
    'write_customer_offboarding_audit',
    'customer_offboarding_audit_event',
    'customer_offboarding_update',
    'customer_offboarding_workflows_query_failed',
    'customer_offboarding_update_failed',
    'customer_offboarding_audit_failed',
    'missing_customer_offboarding_reason',
    'invalid_customer_offboarding_state',
    'customer_offboarding_blocked',
    'open_load_review_completed',
    'open_invoice_review_completed',
    'document_retention_review_completed',
    'portal_access_removed',
    'effective_date'
)) {
    Assert-Contains $backend $needle 'backend offboarding workflow contract'
}

foreach ($needle in @(
    'create table if not exists customer_offboarding_workflows',
    'customer_id uuid not null references customers(id) on delete cascade',
    'owner_user_id uuid references users(id) on delete set null',
    'completed_by_user_id uuid references users(id) on delete set null',
    'customer_offboarding_workflows_company_customer_unique',
    'customer_offboarding_workflows_state_check',
    'idx_customer_offboarding_workflows_customer',
    'idx_customer_offboarding_workflows_state',
    'idx_customer_offboarding_workflows_owner'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'offboarding_workflow',
    'CustomerOffboardingWorkflowRecord',
    'CustomerOffboardingBlocker',
    'customer_offboarding_workflow_table_rows',
    'Offboarding',
    'customer_offboarding_blocker_label',
    'customer_offboarding_update_failed'
)) {
    Assert-Contains $frontend $needle 'frontend offboarding workflow contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'offboarding',
        'customer_offboarding_workflows',
        'open load review',
        'open invoice review',
        'document retention review',
        'portal access removal',
        'customer_offboarding_blocked',
        'customer_offboarding_update'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0208_customer_offboarding_workflows.sql' 'rollback classification'
Assert-Contains $manifest '0208_customer_offboarding_workflows.sql' 'migration manifest'

Write-Output 'Customers offboarding workflow contract passed.'
