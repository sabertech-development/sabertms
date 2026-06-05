$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0174_customer_claims.sql'
$DocsPath = Join-Path $Root 'docs/customers-claims.md'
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
    'create table if not exists customer_claims',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'load_id uuid references loads(id) on delete set null',
    'document_id uuid references documents(id) on delete set null',
    'invoice_id uuid references invoices(id) on delete set null',
    'task_id uuid references tasks(id) on delete set null',
    'claim_number text not null',
    'status text not null',
    'amount numeric(12, 2)',
    'customer_claims_status_check',
    'customer_claims_amount_check',
    'customer_claims_company_customer_number_idx',
    'customer_claims_company_customer_status_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerClaimRecord',
    'CustomerClaimRequest',
    'CustomerClaimsRequest',
    'CustomerClaimsResponse',
    'GET /api/customers/:id/claims',
    'PUT /api/customers/:id/claims',
    'validate_customer_claims_request',
    'normalize_customer_claim_status',
    'fetch_customer_claims',
    'replace_customer_claims',
    'redact_customer_claim_financial_fields',
    'customer_claim_financial_fields_allowed',
    'customer_claim_financial_forbidden',
    'customer_claims_update',
    'write_customer_claims_audit',
    'customer_claims_audit_event',
    'customer_claims_validation_normalizes_statuses_and_rejects_duplicates_or_amounts',
    'customer_claims_route_contract_links_records_redacts_financials_and_audits'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerClaimRecord',
    'claims: Vec<CustomerClaimRecord>',
    '("claims", "Claims")',
    'customer_claim_table_rows',
    'customer_claim_financials',
    'financial_restricted',
    'missing_customer_claim_number',
    'duplicate_customer_claim_number',
    'invalid_customer_claim_status',
    'invalid_customer_claim_amount',
    'too_many_customer_claims',
    'customer_claim_financial_forbidden',
    'GET /api/customers/:id/claims',
    'PUT /api/customers/:id/claims'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Claims',
    'backend/migrations/0174_customer_claims.sql',
    'GET /api/customers/:id/claims',
    'PUT /api/customers/:id/claims',
    'load',
    'document',
    'invoice',
    'task',
    'claim number',
    'status',
    'owner',
    'amount',
    'due date',
    'cause',
    'resolution',
    'financial_restricted: true',
    'customer_claims_update',
    'scripts/customers-claims-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/claims',
    'PUT /api/customers/:id/claims',
    'customer_claim_financial_forbidden',
    'customer_claims_update',
    'permission-gated amount',
    'customer claims'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs claims: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes claims: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0174_customer_claims.sql',
    'compensating',
    'required before customer claims deploy',
    'Preserve tenant-scoped customer claim workflow records'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0174_customer_claims.sql',
    'docs/customers-claims.md',
    'Customers claims contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer claims script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers claims contract passed.'
