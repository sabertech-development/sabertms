$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-compliance-records.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0171_customer_compliance_records.sql'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'Customer Compliance Records',
    'customer_compliance_records',
    'W-9 state',
    'Customer contracts',
    'Insurance requirements',
    'Tax exemption documents',
    'Data retention requirements',
    'Legal hold state',
    'Linked Documents record',
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records',
    'customer_compliance_records_update',
    '0171_customer_compliance_records.sql',
    'no IBM deployment route',
    'no STLoads mutation path'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-compliance-records.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'create table if not exists customer_compliance_records',
    'document_id uuid',
    'record_type text not null',
    'insurance_requirement text',
    'data_retention_requirement text',
    'legal_hold boolean not null default false',
    'missing_required boolean not null default false',
    'customer_compliance_records_type_check',
    'customer_compliance_records_status_check',
    'customer_compliance_records_document_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records',
    'CustomerComplianceRecord',
    'CustomerComplianceRecordsRequest',
    'CustomerComplianceRecordsResponse',
    'validate_customer_compliance_records_request',
    'fetch_customer_compliance_records',
    'replace_customer_compliance_records',
    'write_customer_compliance_records_audit',
    'customer_compliance_records_audit_event',
    'customer_compliance_records_update',
    'missing_customer_compliance_requirement',
    'duplicate_customer_compliance_requirement',
    'invalid_customer_compliance_record_type',
    'invalid_customer_compliance_status',
    'invalid_customer_compliance_date_range',
    'customer_compliance_records_query_failed',
    'customer_compliance_records_update_failed',
    'customer_compliance_records_audit_failed',
    'compliance_records'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend/src/api/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerComplianceRecord',
    'compliance_records: Vec<CustomerComplianceRecord>',
    'Compliance',
    'customer_compliance_record_table_rows',
    'customer_compliance_status_label',
    'customer_compliance_controls',
    'legal_hold',
    'missing_required',
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend/src/pages/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records',
    'docs/customers-compliance-records.md',
    'scripts/customers-compliance-records-check.ps1',
    'customer_compliance_records_update'
)) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records',
    'customer_compliance_records_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-documentation.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0171_customer_compliance_records.sql',
    'compensating',
    'customer compliance records'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/migration-rollback-classification.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-compliance-records.md',
    'backend/migrations/0171_customer_compliance_records.sql',
    'frontend/src/pages/customers.rs',
    'Customers compliance records contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "scripts/customers-compliance-records-check.ps1: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Host "Missing: $_" }
    throw "Customers compliance records contract failed with $($Missing.Count) missing item(s)."
}

Write-Host 'Customers compliance records contract passed.'
