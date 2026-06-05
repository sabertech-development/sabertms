$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0204_customer_margin_policies.sql'
$DocsPath = Join-Path $Root 'docs/customers-margin-policy.md'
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
    'create table if not exists customer_margin_policies',
    'customer_id uuid not null references customers(id) on delete cascade',
    'minimum_margin_pct numeric',
    'approval_threshold_amount numeric',
    'exception_approver text',
    'effective_date date',
    'expiration_date date',
    'new_load_enforcement boolean not null default true',
    'pricing_workflow_required boolean not null default true',
    'pricing_review_queue text',
    'customer_margin_policies_company_customer_unique',
    'customer_margin_policies_margin_check',
    'customer_margin_policies_threshold_check',
    'customer_margin_policies_date_range_check',
    'customer_margin_policies_approver_check',
    'idx_customer_margin_policies_pricing_workflow',
    'idx_customer_margin_policies_new_load'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/margin-policy',
    'PUT /api/customers/:id/margin-policy',
    'CustomerMarginPolicyRecord',
    'CustomerMarginPolicyRequest',
    'CustomerMarginPolicyResponse',
    'margin_policy: CustomerMarginPolicyRecord',
    'CUSTOMER_RATE_FIELDS',
    'customer_margin_policy_forbidden',
    'redact_customer_margin_policy',
    'validate_customer_margin_policy_request',
    'customer_margin_policy_requires_pricing_approval',
    'fetch_customer_margin_policy',
    'upsert_customer_margin_policy',
    'write_customer_margin_policy_audit',
    'customer_margin_policy_audit_event',
    'customer_margin_policy_update',
    'customer_margin_policy_query_failed',
    'customer_margin_policy_update_failed',
    'customer_margin_policy_audit_failed',
    'customer_margin_policy_route_contract_gates_pricing_and_audits_exceptions',
    'customer_margin_policy_validation_links_new_load_and_pricing_approval',
    'customer_margin_policy_redacts_and_audits_exception_controls'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy backend: $Fragment"
    }
}

foreach ($Fragment in @(
    '("margin-policy", "Margin Policy")',
    'CustomerMarginPolicyRecord',
    'margin_policy: CustomerMarginPolicyRecord',
    'customer_margin_policy_table_rows',
    'customer_margin_policy_limits',
    'customer_margin_policy_approval',
    'customer_margin_policy_workflow',
    'GET /api/customers/:id/margin-policy',
    'PUT /api/customers/:id/margin-policy',
    'financial_restricted'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Margin Policy',
    'backend/migrations/0204_customer_margin_policies.sql',
    'GET /api/customers/:id/margin-policy',
    'PUT /api/customers/:id/margin-policy',
    'minimum_margin_pct',
    'approval_threshold_amount',
    'exception_approver',
    'new_load_enforcement',
    'pricing_workflow_required',
    'pricing_review_queue',
    'POST /api/loadboard/loads',
    'POST /api/loadboard/loads/tenders/:tender_id/pricing-review',
    'customer_margin_policy_update',
    'scripts/customers-margin-policy-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/margin-policy',
    'PUT /api/customers/:id/margin-policy',
    'margin policy',
    'minimum margin',
    'approval threshold',
    'exception approver',
    'New Load',
    'pricing workflow',
    'customer_margin_policy_query_failed',
    'customer_margin_policy_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs margin policy: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes margin policy: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0204_customer_margin_policies.sql',
    'compensating',
    'required before customer margin policy deploy',
    'Preserve tenant-scoped customer margin policies'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0204_customer_margin_policies.sql',
    'docs/customers-margin-policy.md',
    'Customers margin policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer margin policy script: $Fragment"
    }
}

if ($Manifest.IndexOf('backend/migrations/0204_customer_margin_policies.sql', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customer margin policy migration manifest entry'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers margin policy contract passed.'
