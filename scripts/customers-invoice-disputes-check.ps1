$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0176_customer_invoice_disputes.sql'
$DocsPath = Join-Path $Root 'docs/customers-invoice-disputes.md'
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
    'create table if not exists customer_invoice_disputes',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'invoice_id uuid references invoices(id) on delete set null',
    'task_id uuid references tasks(id) on delete set null',
    'dispute_number text not null',
    'dispute_reason text not null',
    'amount numeric(12, 2)',
    'required_document_types text[] not null default',
    'customer_invoice_disputes_status_check',
    'customer_invoice_disputes_amount_check',
    'customer_invoice_disputes_company_customer_number_idx',
    'customer_invoice_disputes_company_customer_status_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerInvoiceDisputeRecord',
    'CustomerInvoiceDisputeRequest',
    'CustomerInvoiceDisputesRequest',
    'CustomerInvoiceDisputesResponse',
    'GET /api/customers/:id/invoice-disputes',
    'PUT /api/customers/:id/invoice-disputes',
    'validate_customer_invoice_disputes_request',
    'normalize_customer_invoice_dispute_status',
    'normalize_customer_invoice_dispute_documents',
    'fetch_customer_invoice_disputes',
    'replace_customer_invoice_disputes',
    'redact_customer_invoice_dispute_financial_fields',
    'customer_invoice_dispute_financial_fields_allowed',
    'customer_invoice_dispute_financial_forbidden',
    'customer_invoice_disputes_update',
    'write_customer_invoice_disputes_audit',
    'customer_invoice_disputes_audit_event',
    'customer_invoice_disputes_validation_tracks_required_documents_and_rejects_bad_values',
    'customer_invoice_disputes_route_contract_links_invoices_documents_and_audits'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerInvoiceDisputeRecord',
    'invoice_disputes: Vec<CustomerInvoiceDisputeRecord>',
    '("invoice-disputes", "Invoice Disputes")',
    'customer_invoice_dispute_table_rows',
    'customer_invoice_dispute_financials',
    'financial_restricted',
    'missing_customer_invoice_dispute_number',
    'duplicate_customer_invoice_dispute_number',
    'missing_customer_invoice_dispute_reason',
    'invalid_customer_invoice_dispute_status',
    'invalid_customer_invoice_dispute_amount',
    'too_many_customer_invoice_disputes',
    'too_many_customer_invoice_dispute_documents',
    'customer_invoice_dispute_financial_forbidden',
    'GET /api/customers/:id/invoice-disputes',
    'PUT /api/customers/:id/invoice-disputes'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Invoice Disputes',
    'backend/migrations/0176_customer_invoice_disputes.sql',
    'GET /api/customers/:id/invoice-disputes',
    'PUT /api/customers/:id/invoice-disputes',
    'invoice',
    'task',
    'dispute number',
    'dispute reason',
    'owner',
    'amount',
    'status',
    'due date',
    'required document types',
    'resolution',
    'financial_restricted: true',
    'customer_invoice_disputes_update',
    'scripts/customers-invoice-disputes-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/invoice-disputes',
    'PUT /api/customers/:id/invoice-disputes',
    'customer_invoice_dispute_financial_forbidden',
    'customer_invoice_disputes_update',
    'permission-gated amount',
    'customer invoice disputes'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs invoice disputes: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes invoice disputes: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0176_customer_invoice_disputes.sql',
    'compensating',
    'required before customer invoice disputes deploy',
    'Preserve tenant-scoped customer invoice dispute workflow records'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0176_customer_invoice_disputes.sql',
    'docs/customers-invoice-disputes.md',
    'Customers invoice disputes contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer invoice disputes script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers invoice disputes contract passed.'
