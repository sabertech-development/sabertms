$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0179_customer_approval_workflows.sql'
$DocsPath = Join-Path $Root 'docs/customers-approval-workflows.md'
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
    'create table if not exists customer_approval_workflows',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'approval_type text not null',
    'status text not null default',
    'requested_change_summary text not null',
    'effective_route text not null',
    'requested_by text',
    'approver text',
    'approved_at timestamptz',
    'rejection_notes text',
    'customer_approval_workflows_type_check',
    'customer_approval_workflows_status_check',
    'customer_approval_workflows_decision_check',
    'customer_approval_workflows_company_customer_status_idx',
    'customer_approval_workflows_one_pending_type_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerApprovalWorkflowRecord',
    'CustomerApprovalWorkflowRequest',
    'CustomerApprovalDecisionRequest',
    'CustomerApprovalWorkflowsResponse',
    'CustomerApprovalWorkflowResponse',
    'GET /api/customers/:id/approval-workflows',
    'POST /api/customers/:id/approval-workflows',
    'PATCH /api/customers/:id/approval-workflows/:approval_id',
    'validate_customer_approval_workflow_request',
    'validate_customer_approval_decision_request',
    'customer_change_requires_approval',
    'customer_approval_is_effective',
    'fetch_customer_approval_workflows',
    'insert_customer_approval_workflow',
    'decide_customer_approval_workflow',
    'write_customer_approval_workflow_audit',
    'customer_approval_workflow_audit_event',
    'customer_approval_requested',
    'customer_approval_approved',
    'customer_approval_rejected',
    'customer_approval_required',
    'customer_approval_workflows_query_failed',
    'customer_approval_workflow_create_failed',
    'customer_approval_workflow_update_failed',
    'customer_approval_workflow_audit_failed',
    'customer_approval_workflows_validation_protects_required_change_types',
    'customer_approval_workflows_route_contract_requires_decision_audit_and_gating'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerApprovalWorkflowRecord',
    'approval_workflows: Vec<CustomerApprovalWorkflowRecord>',
    '("approvals", "Approvals")',
    'customer_approval_workflow_table_rows',
    'customer_approval_workflow_status',
    'customer_approval_workflow_decision',
    'missing_customer_approval_type',
    'invalid_customer_approval_type',
    'missing_customer_approval_summary',
    'missing_customer_approval_route',
    'invalid_customer_approval_decision',
    'missing_customer_approval_reason',
    'customer_approval_required',
    'customer_approval_already_decided',
    'GET /api/customers/:id/approval-workflows',
    'POST /api/customers/:id/approval-workflows',
    'PATCH /api/customers/:id/approval-workflows/:approval_id'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Approval Workflows',
    'backend/migrations/0179_customer_approval_workflows.sql',
    'GET /api/customers/:id/approval-workflows',
    'POST /api/customers/:id/approval-workflows',
    'PATCH /api/customers/:id/approval-workflows/:approval_id',
    'credit limit changes',
    'payment term changes',
    'rate changes',
    'billing rule changes',
    'merge',
    'archive',
    'blocked status removal',
    'approver',
    'approval timestamp',
    'rejection notes',
    'customer_approval_required',
    'customer_approval_approved',
    'customer_approval_rejected',
    'scripts/customers-approval-workflows-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/approval-workflows',
    'POST /api/customers/:id/approval-workflows',
    'PATCH /api/customers/:id/approval-workflows/:approval_id',
    'customer_approval_requested',
    'customer_approval_approved',
    'customer_approval_rejected',
    'customer_approval_required',
    'customer approval workflows'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs approval workflows: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes approval workflows: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0179_customer_approval_workflows.sql',
    'compensating',
    'required before customer approval workflows deploy',
    'Preserve tenant-scoped customer approval workflows'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0179_customer_approval_workflows.sql',
    'docs/customers-approval-workflows.md',
    'Customers approval workflows contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer approval workflows script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers approval workflows contract passed.'
