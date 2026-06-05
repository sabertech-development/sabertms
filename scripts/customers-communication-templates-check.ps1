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
$migration = 'backend/migrations/0209_customer_communication_templates.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-communication-templates.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    '/:id/communication-templates',
    'get_customer_communication_templates',
    'put_customer_communication_templates',
    'CustomerCommunicationTemplateRecord',
    'CustomerCommunicationTemplateRequest',
    'CustomerCommunicationTemplatesRequest',
    'CustomerCommunicationTemplatesResponse',
    'validate_customer_communication_templates_request',
    'fetch_customer_communication_templates',
    'replace_customer_communication_templates',
    'redact_customer_communication_templates',
    'customer_communication_template_restricted_fields_allowed',
    'write_customer_communication_templates_audit',
    'customer_communication_templates_audit_event',
    'customer_communication_templates_update',
    'missing_customer_communication_template_name',
    'invalid_customer_communication_template_type',
    'customer_communication_template_approval_required',
    'customer_communication_template_restricted_field_forbidden',
    'duplicate_customer_communication_template_key',
    'too_many_customer_communication_templates',
    'customer_communication_templates_query_failed',
    'customer_communication_templates_update_failed',
    'customer_communication_templates_audit_failed',
    'tracking_update',
    'tender_response',
    'document_request',
    'billing_notice',
    'escalation_notice',
    'approval_status',
    'restricted_merge_fields'
)) {
    Assert-Contains $backend $needle 'backend communication templates contract'
}

foreach ($needle in @(
    'create table if not exists customer_communication_templates',
    'customer_id uuid not null references customers(id) on delete cascade',
    'approved_by_user_id uuid references users(id) on delete set null',
    'customer_communication_templates_company_customer_key_unique',
    'customer_communication_templates_type_check',
    'customer_communication_templates_approval_check',
    'idx_customer_communication_templates_customer',
    'idx_customer_communication_templates_type',
    'idx_customer_communication_templates_approval'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'communication_templates',
    'CustomerCommunicationTemplateRecord',
    'customer_communication_template_table_rows',
    'Communication Templates',
    'customer_communication_template_approval_label',
    'customer_communication_template_restricted_field_forbidden'
)) {
    Assert-Contains $frontend $needle 'frontend communication templates contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'communication-templates',
        'customer_communication_templates',
        'tracking updates',
        'tender responses',
        'document requests',
        'billing notices',
        'escalation notices',
        'approval before template activation',
        'restricted merge fields',
        'customer_communication_templates_update'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0209_customer_communication_templates.sql' 'rollback classification'
Assert-Contains $manifest '0209_customer_communication_templates.sql' 'migration manifest'

Write-Output 'Customers communication templates contract passed.'
