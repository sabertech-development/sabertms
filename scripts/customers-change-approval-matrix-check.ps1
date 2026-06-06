param()

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

function Read-RepoFile([string]$RelativePath) {
    Get-Content -Raw -Path (Join-Path $Root $RelativePath)
}
function Assert-Contains([string]$Content, [string]$Needle, [string]$Message) {
    if (-not $Content.Contains($Needle)) { throw $Message }
}
function Assert-NotContains([string]$Content, [string]$Needle, [string]$Message) {
    if ($Content.Contains($Needle)) { throw $Message }
}

$backend = Read-RepoFile "backend/src/api/customers.rs"
$frontend = Read-RepoFile "frontend/src/pages/customers.rs"
$routeDocs = Read-RepoFile "docs/customers-route-documentation.md"
$apiRoutes = Read-RepoFile "apiroutes.md"
$tasks = Read-RepoFile "customers.md"
$manifest = Read-RepoFile "docs/migration-manifest.sha256"
$rollback = Read-RepoFile "docs/migration-rollback-classification.md"
$migrationPath = Join-Path $Root "backend/migrations/0245_customer_change_approval_matrix.sql"
$featureDocPath = Join-Path $Root "docs/customers-change-approval-matrix.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer change approval matrix migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer change approval matrix documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_change_approval_matrix",
    "change_type text not null",
    "customer_segment text not null",
    "risk_level text not null",
    "field_sensitivity text not null",
    "approver_role text not null",
    "approval_queue text not null",
    "customer_change_approval_matrix_unique",
    "customer_change_approval_matrix_lookup_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/change-approval-matrix",
    "PUT /api/customers/:id/change-approval-matrix",
    "change_approval_matrix",
    "CustomerChangeApprovalMatrixRule",
    "CustomerChangeApprovalMatrixRequest",
    "CustomerChangeApprovalMatrixResponse",
    "fetch_customer_change_approval_matrix",
    "replace_customer_change_approval_matrix",
    "validate_customer_change_approval_matrix_request",
    "customer_change_approval_matrix_route_owner",
    "customer_change_approval_matrix_prevents_unauthorized_approval",
    "write_customer_change_approval_matrix_audit",
    "customer_change_approval_matrix_audit_event",
    "customer_change_approval_matrix_update",
    "customer_change_approval_matrix_query_failed",
    "customer_change_approval_matrix_update_failed",
    "customer_change_approval_matrix_audit_failed",
    "customer_change_approval_matrix_unauthorized_approval",
    "missing_customer_change_approval_matrix_approver",
    "invalid_customer_change_approval_matrix_risk",
    "invalid_customer_change_approval_matrix_sensitivity",
    "duplicate_customer_change_approval_matrix_rule",
    "too_many_customer_change_approval_matrix_rules"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    '("change-approval-matrix", "Approval Matrix")',
    "change_approval_matrix: Vec<CustomerChangeApprovalMatrixRule>",
    "customer_change_approval_matrix_table_rows",
    "change type",
    "customer segment",
    "risk level",
    "field sensitivity",
    "approver",
    "approval queue",
    "unauthorized approvals"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/change-approval-matrix",
    "PUT /api/customers/:id/change-approval-matrix",
    "change_approval_matrix",
    "change type",
    "customer segment",
    "risk level",
    "field sensitivity",
    "approval requests",
    "unauthorized approvals",
    "customer_change_approval_matrix_update",
    "customer_change_approval_matrix_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0245_customer_change_approval_matrix.sql" "migration manifest missing change approval matrix migration"
Assert-Contains $rollback "0245_customer_change_approval_matrix.sql" "rollback classification missing change approval matrix migration"
Assert-NotContains $tasks "Add customer change approval matrix." "completed customer change approval matrix task was not removed"
Assert-Contains $tasks "1. [ ] Add customer operational playbook." "customers.md was not renumbered after removing task 1"

Write-Host "customer change approval matrix contract verified"
