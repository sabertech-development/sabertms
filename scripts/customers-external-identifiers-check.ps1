$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0180_customer_external_identifiers.sql'
$DocsPath = Join-Path $Root 'docs/customers-external-identifiers.md'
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
    'create table if not exists customer_external_identifiers',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'identifier_type text not null',
    'identifier_value text not null',
    'restricted boolean not null default true',
    'accounting_system',
    'edi_partner',
    'crm',
    'stloads',
    'portal',
    'legacy_import',
    'customer_external_identifiers_type_check',
    'customer_external_identifiers_company_customer_type_idx',
    'customer_external_identifiers_company_type_value_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerExternalIdentifierRecord',
    'CustomerExternalIdentifierRequest',
    'CustomerExternalIdentifiersRequest',
    'CustomerExternalIdentifiersResponse',
    'GET /api/customers/:id/external-identifiers',
    'PUT /api/customers/:id/external-identifiers',
    'validate_customer_external_identifiers_request',
    'normalize_customer_external_identifier_type',
    'customer_external_identifier_fields_allowed',
    'customer_require_external_identifier_permission',
    'redact_customer_external_identifiers',
    'fetch_customer_external_identifiers',
    'replace_customer_external_identifiers',
    'write_customer_external_identifiers_audit',
    'customer_external_identifiers_audit_event',
    'customer_external_identifiers_update',
    'customer_external_identifier_forbidden',
    'customer_external_identifiers_query_failed',
    'customer_external_identifiers_update_failed',
    'customer_external_identifiers_audit_failed',
    'customer_external_identifiers_validation_normalizes_required_identifier_types',
    'customer_external_identifiers_route_contract_requires_permission_uniqueness_and_audit'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerExternalIdentifierRecord',
    'external_identifiers: Vec<CustomerExternalIdentifierRecord>',
    '("external-identifiers", "Identifiers")',
    'customer_external_identifier_table_rows',
    'customer_external_identifier_access',
    'missing_customer_external_identifier_type',
    'duplicate_customer_external_identifier_type',
    'invalid_customer_external_identifier_type',
    'missing_customer_external_identifier_value',
    'too_many_customer_external_identifiers',
    'customer_external_identifier_forbidden',
    'GET /api/customers/:id/external-identifiers',
    'PUT /api/customers/:id/external-identifiers'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer External Identifiers',
    'backend/migrations/0180_customer_external_identifiers.sql',
    'GET /api/customers/:id/external-identifiers',
    'PUT /api/customers/:id/external-identifiers',
    'accounting system id',
    'EDI partner id',
    'CRM id',
    'STLoads id',
    'portal id',
    'legacy import id',
    'permission-gated',
    'customer_external_identifiers_update',
    'scripts/customers-external-identifiers-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/external-identifiers',
    'PUT /api/customers/:id/external-identifiers',
    'external_identifiers',
    'customer_external_identifiers_update',
    'customer_external_identifier_forbidden',
    'customer external identifiers'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs external identifiers: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes external identifiers: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0180_customer_external_identifiers.sql',
    'compensating',
    'required before customer external identifiers deploy',
    'Preserve tenant-scoped customer external identifiers'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0180_customer_external_identifiers.sql',
    'docs/customers-external-identifiers.md',
    'Customers external identifiers contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer external identifiers script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers external identifiers contract passed.'
