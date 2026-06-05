$ErrorActionPreference = "Stop"

function Require-File {
    param([string]$Path)
    if (-not (Test-Path $Path)) {
        throw "Missing required file: $Path"
    }
}

function Require-Token {
    param([string]$Path, [string]$Token)
    $content = Get-Content -Raw $Path
    if (-not $content.Contains($Token)) {
        throw "Missing token '$Token' in $Path"
    }
}

$backend = "backend/src/api/customers.rs"
$frontend = "frontend/src/pages/customers.rs"
$migration = "backend/migrations/0227_customer_purge_workflows.sql"
$doc = "docs/customers-purge-workflow.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"
$rollback = "docs/migration-rollback-classification.md"
$manifest = "docs/migration-manifest.sha256"

@($backend, $frontend, $migration, $doc, $routeDoc, $apiRoutes, $rollback, $manifest) | ForEach-Object {
    Require-File $_
}

@(
    "/:id/purge/preview",
    "/:id/purge",
    "preview_customer_purge_workflow",
    "execute_customer_purge_workflow",
    "CustomerPurgeWorkflowRecord",
    "CustomerPurgePreviewResponse",
    "CustomerPurgeExecuteRequest",
    "CustomerPurgeExecuteResponse",
    "CustomerPurgeBlocker",
    "CustomerPurgeAffectedRecords",
    "customer_require_purge_admin_permission",
    "build_customer_purge_preview",
    "customer_purge_retention_eligibility",
    "customer_purge_active_operational_references",
    "insert_customer_purge_workflow",
    "write_customer_purge_workflow_audit",
    "customer_purge_workflow_audit_event",
    "customer_purge_previewed",
    "customer_purge_executed",
    "customer_purge_blocked",
    "customer_purge_admin_required",
    "customer_purge_reason_required",
    "customer_purge_confirmation_required",
    "customer_purge_retention_not_eligible",
    "customer_purge_legal_hold_active",
    "customer_purge_active_references",
    "customer_purge_preview_failed",
    "customer_purge_execute_failed",
    "customer_purge_audit_failed",
    "retention eligibility",
    "legal hold",
    "active operational references",
    "affected records before purge",
    "purge decisions"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "create table if not exists customer_purge_workflows",
    "decision_state text not null",
    "retention_eligible boolean not null default false",
    "legal_hold_active boolean not null default false",
    "active_operational_references jsonb not null default",
    "affected_records jsonb not null default",
    "customer_purge_workflows_company_customer_idx",
    "customer_purge_workflows_decision_idx",
    "jsonb_typeof(active_operational_references) = 'object'",
    "jsonb_typeof(affected_records) = 'object'"
) | ForEach-Object { Require-Token $migration $_ }

@(
    "purge_workflow",
    "CustomerPurgeWorkflowRecord",
    "customer_purge_workflow_table_rows",
    "Purge Workflow",
    "customer_purge_workflow_state_label",
    "customer_purge_execute_failed",
    "retention eligibility",
    "legal hold",
    "active operational references",
    "affected records before purge"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "purge/preview",
    "customer_purge_workflow",
    "retention eligibility",
    "legal hold",
    "active operational references",
    "affected records before purge",
    "purge decisions",
    "customer_purge_previewed",
    "customer_purge_executed",
    "customer_purge_blocked"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Require-Token $rollback "backend/migrations/0227_customer_purge_workflows.sql"
Require-Token $manifest "0227_customer_purge_workflows.sql"

Write-Host "Customer purge workflow checks passed."
