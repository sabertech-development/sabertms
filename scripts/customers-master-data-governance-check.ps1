$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0195_customer_master_data_governance.sql'
$DocsPath = Join-Path $Root 'docs/customers-master-data-governance.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'
$ManifestPath = Join-Path $Root 'docs/migration-manifest.sha256'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$Manifest = Get-Content -Raw -LiteralPath $ManifestPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_master_data_governance',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'source_of_truth text not null',
    'data_steward text not null',
    'accountable_owner text not null',
    'governed_fields text[] not null default',
    'approval_required boolean not null default true',
    'approval_workflow_id uuid references customer_approval_workflows(id) on delete set null',
    'last_decision_state text',
    'last_decision_by text',
    'last_decision_reason text',
    'customer_master_data_governance_company_customer_unique',
    'customer_master_data_governance_decision_state_check',
    'idx_customer_master_data_governance_fields'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerMasterDataGovernanceRecord',
    'CustomerMasterDataGovernanceRequest',
    'CustomerMasterDataGovernanceResponse',
    'master_data_governance: CustomerMasterDataGovernanceRecord',
    'GET /api/customers/:id/master-data-governance',
    'PUT /api/customers/:id/master-data-governance',
    'validate_customer_master_data_governance_request',
    'normalize_customer_governance_field',
    'customer_governed_profile_changes',
    'master_data_governance',
    'master_data_governance',
    'customer_governance_approval_required',
    'fetch_customer_master_data_governance',
    'upsert_customer_master_data_governance',
    'write_customer_master_data_governance_audit',
    'customer_master_data_governance_audit_event',
    'customer_master_data_governance_update',
    'customer_governance_query_failed',
    'customer_governance_update_failed',
    'customer_governance_audit_failed',
    'customer_master_data_governance_contract_requires_steward_owner_approval_and_audit'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerMasterDataGovernanceRecord',
    'master_data_governance: CustomerMasterDataGovernanceRecord',
    '("master-data-governance", "Governance")',
    'Source of truth',
    'Data steward',
    'Accountable owner',
    'Governed fields',
    'Approval required',
    'customer_governance_last_decision',
    'GET /api/customers/:id/master-data-governance',
    'PUT /api/customers/:id/master-data-governance',
    'customer_governance_approval_required'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Master Data Governance',
    'backend/migrations/0195_customer_master_data_governance.sql',
    'GET /api/customers/:id/master-data-governance',
    'PUT /api/customers/:id/master-data-governance',
    'source of truth',
    'data steward',
    'accountable owner',
    'customer_governance_approval_required',
    'customer_master_data_governance_update',
    'scripts/customers-master-data-governance-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/master-data-governance',
    'PUT /api/customers/:id/master-data-governance',
    'master data governance',
    'customer_governance_approval_required',
    'customer_master_data_governance_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs master data governance: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes master data governance: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0195_customer_master_data_governance.sql',
    'compensating',
    'required before customer master data governance deploy',
    'Preserve tenant-scoped customer master data governance'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0195_customer_master_data_governance.sql',
    'docs/customers-master-data-governance.md',
    'Customers master data governance contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer master data governance script: $Fragment"
    }
}

if ($Manifest.IndexOf('backend/migrations/0195_customer_master_data_governance.sql', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customer master data governance migration manifest entry'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers master data governance contract passed.'
