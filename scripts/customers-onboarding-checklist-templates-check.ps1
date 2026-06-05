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
$migration = 'backend/migrations/0207_customer_onboarding_checklist_templates.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-onboarding-checklist-templates.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    '/:id/onboarding-checklist-templates',
    '/:id/onboarding-checklist-templates/apply',
    'get_customer_onboarding_checklist_templates',
    'put_customer_onboarding_checklist_templates',
    'apply_customer_onboarding_checklist_templates',
    'onboarding_checklist_templates',
    'CustomerOnboardingChecklistTemplateRecord',
    'CustomerOnboardingChecklistItemRecord',
    'CustomerOnboardingChecklistTemplatesRequest',
    'CustomerOnboardingChecklistApplyResponse',
    'validate_customer_onboarding_checklist_templates_request',
    'fetch_customer_onboarding_checklist_templates',
    'replace_customer_onboarding_checklist_templates',
    'apply_customer_onboarding_checklist_template_tasks',
    'write_customer_onboarding_checklist_templates_audit',
    'customer_onboarding_checklist_templates_audit_event',
    'customer_onboarding_checklist_templates_update',
    'customer_onboarding_checklist_templates_apply',
    'customer_onboarding_checklist_templates_query_failed',
    'customer_onboarding_checklist_templates_update_failed',
    'customer_onboarding_checklist_templates_apply_failed',
    'customer_onboarding_checklist_templates_audit_failed',
    'missing_customer_onboarding_checklist_template_name',
    'missing_customer_onboarding_checklist_item_title',
    'duplicate_customer_onboarding_checklist_template',
    'duplicate_customer_onboarding_checklist_item',
    'too_many_customer_onboarding_checklist_templates',
    'too_many_customer_onboarding_checklist_items',
    'invalid_customer_onboarding_checklist_due_offset',
    "customer_onboarding_checklist"
)) {
    Assert-Contains $backend $needle 'backend onboarding checklist contract'
}

foreach ($needle in @(
    'create table if not exists customer_onboarding_checklist_templates',
    'create table if not exists customer_onboarding_checklist_items',
    'customer_id uuid not null references customers(id) on delete cascade',
    'template_id uuid not null references customer_onboarding_checklist_templates(id) on delete cascade',
    'owner_user_id uuid references users(id) on delete set null',
    'created_task_id uuid references tasks(id) on delete set null',
    'customer_onboarding_checklist_templates_company_customer_unique',
    'customer_onboarding_checklist_items_template_key_unique',
    'customer_onboarding_checklist_items_due_offset_check',
    'idx_customer_onboarding_checklist_templates_target',
    'idx_customer_onboarding_checklist_items_task',
    'idx_customer_onboarding_checklist_items_owner'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'onboarding_checklist_templates',
    'CustomerOnboardingChecklistTemplateRecord',
    'CustomerOnboardingChecklistItemRecord',
    'customer_onboarding_checklist_template_table_rows',
    'Onboarding Checklist',
    'customer_onboarding_checklist_item_owner_due',
    'customer_onboarding_checklist_templates_apply_failed'
)) {
    Assert-Contains $frontend $needle 'frontend onboarding checklist contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'onboarding-checklist-templates',
        'customer_onboarding_checklist_templates',
        'customer_onboarding_checklist_items',
        'customer_onboarding_checklist',
        'created tasks',
        'completion'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0207_customer_onboarding_checklist_templates.sql' 'rollback classification'
Assert-Contains $manifest '0207_customer_onboarding_checklist_templates.sql' 'migration manifest'

Write-Output 'Customers onboarding checklist templates contract passed.'
