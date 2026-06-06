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
$migrationPath = Join-Path $Root "backend/migrations/0250_customer_data_ownership_labels.sql"
$featureDocPath = Join-Path $Root "docs/customers-data-ownership-labels.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer data ownership labels migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer data ownership labels documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_data_ownership_labels",
    "customer_section text not null",
    "accountable_owner_group text not null",
    "supporting_owner_groups text[] not null default '{}'::text[]",
    "task_queue text",
    "approval_queue text",
    "data_quality_queue text",
    "customer_data_ownership_labels_unique",
    "customer_data_ownership_labels_customer_idx",
    "customer_data_ownership_labels_owner_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/data-ownership-labels",
    "PUT /api/customers/:id/data-ownership-labels",
    "data_ownership_labels",
    "CustomerDataOwnershipLabelRecord",
    "CustomerDataOwnershipLabelRequest",
    "CustomerDataOwnershipLabelsRequest",
    "CustomerDataOwnershipLabelsResponse",
    "fetch_customer_data_ownership_labels",
    "replace_customer_data_ownership_labels",
    "validate_customer_data_ownership_labels_request",
    "customer_data_ownership_label_for_section",
    "customer_data_ownership_route_task_owner",
    "customer_data_ownership_route_approval_owner",
    "customer_data_ownership_route_data_quality_owner",
    "customer_data_ownership_audit_payload",
    "write_customer_data_ownership_labels_audit",
    "customer_data_ownership_labels_audit_event",
    "customer_data_ownership_labels_update",
    "customer_data_ownership_labels_query_failed",
    "customer_data_ownership_labels_update_failed",
    "customer_data_ownership_labels_audit_failed",
    "invalid_customer_data_ownership_section",
    "missing_customer_data_ownership_owner_group",
    "duplicate_customer_data_ownership_label",
    "too_many_customer_data_ownership_labels",
    "label each customer section with accountable owner group",
    "use ownership labels in tasks, approvals, data quality issues, and audit"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    '("data-ownership-labels", "Ownership")',
    "data_ownership_labels: Vec<CustomerDataOwnershipLabelRecord>",
    "customer_data_ownership_label_table_rows",
    "accountable owner group",
    "supporting owner groups",
    "task queue",
    "approval queue",
    "data quality queue",
    "ownership labels"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/data-ownership-labels",
    "PUT /api/customers/:id/data-ownership-labels",
    "data_ownership_labels",
    "accountable owner group",
    "tasks",
    "approvals",
    "data quality issues",
    "audit",
    "customer_data_ownership_labels_update",
    "customer_data_ownership_labels_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0250_customer_data_ownership_labels.sql" "migration manifest missing data ownership labels migration"
Assert-Contains $rollback "0250_customer_data_ownership_labels.sql" "rollback classification missing data ownership labels migration"
Assert-NotContains $tasks "Add customer data ownership labels." "completed customer data ownership labels task was not removed"
Assert-Contains $tasks "1. [ ] Add customer API versioning." "customers.md was not renumbered after removing task 1"

Write-Host "customer data ownership labels contract verified"
