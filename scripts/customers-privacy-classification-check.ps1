$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0181_customer_privacy_classification.sql'
$DocsPath = Join-Path $Root 'docs/customers-privacy-classification.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_privacy_classification_rules',
    'field_name text not null',
    'classification text not null',
    'applies_to text[] not null default',
    'redaction_permission text',
    'redacted_placeholder text not null default',
    'audit_redacted boolean not null default true',
    'search_redacted boolean not null default true',
    'export_redacted boolean not null default true',
    'public',
    'internal',
    'sensitive',
    'financial',
    'contact',
    'credential_adjacent',
    'customer_privacy_classification_rules_class_check',
    'customer_privacy_classification_rules_company_field_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerPrivacyClassificationRecord',
    'CustomerPrivacyClassificationResponse',
    'GET /api/customers/:id/privacy-classification',
    'privacy_classifications',
    'customer_privacy_classifications',
    'customer_privacy_classification_for_field',
    'customer_privacy_redaction_required',
    'customer_privacy_classifications_for_user',
    'redact_customer_audit_value',
    'redact_customer_activity_value',
    'customer_export_redacted_fields',
    'customer_privacy_classification_route_contract_covers_redaction_surfaces',
    'customer_privacy_classification_drives_audit_search_and_export_redaction',
    'public',
    'internal',
    'sensitive',
    'financial',
    'contact',
    'credential_adjacent'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerPrivacyClassificationRecord',
    'privacy_classifications: Vec<CustomerPrivacyClassificationRecord>',
    '("privacy", "Privacy")',
    'customer_privacy_classification_table_rows',
    'customer_privacy_classification_redaction',
    'GET /api/customers/:id/privacy-classification',
    'customer_privacy_classification_query_failed'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Privacy Classification',
    'backend/migrations/0181_customer_privacy_classification.sql',
    'GET /api/customers/:id/privacy-classification',
    'public',
    'internal',
    'sensitive',
    'financial',
    'contact',
    'credential-adjacent',
    'list',
    'detail',
    'export',
    'audit',
    'search',
    'scripts/customers-privacy-classification-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/privacy-classification',
    'privacy_classifications',
    'customer_privacy_classification_query_failed',
    'customer privacy classification',
    'public, internal, sensitive, financial, contact, and credential-adjacent'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs privacy classification: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes privacy classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0181_customer_privacy_classification.sql',
    'compensating',
    'required before customer privacy classification deploy',
    'Preserve tenant-scoped customer privacy classification rules'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0181_customer_privacy_classification.sql',
    'docs/customers-privacy-classification.md',
    'Customers privacy classification contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer privacy classification script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers privacy classification contract passed.'
