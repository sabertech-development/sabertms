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
$migrationPath = Join-Path $Root "backend/migrations/0251_customer_sandbox_record_policy.sql"
$featureDocPath = Join-Path $Root "docs/customers-sandbox-record-policy.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer sandbox record policy migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer sandbox record policy documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "alter table customers add column if not exists sandbox_record boolean not null default false",
    "alter table customers add column if not exists sandbox_reason text",
    "alter table customers add column if not exists sandbox_created_by_user_id uuid",
    "customers_sandbox_record_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "sandbox_record",
    "sandbox_reason",
    "sandbox_created_by_user_id",
    "CustomerSandboxRecordPolicy",
    "customer_sandbox_record_policy",
    "customer_prevent_sandbox_production_load",
    "customer_prevent_sandbox_export",
    "customer_prevent_sandbox_invoice",
    "customer_prevent_sandbox_tender",
    "customer_prevent_sandbox_notification",
    "customer_default_excludes_sandbox_records",
    "customer_sandbox_record_policy_audit_event",
    "customer_sandbox_record_policy_update",
    "customer_sandbox_record_blocked",
    "sandbox records from production loads, exports, invoices, tenders, and customer notifications",
    "hide sandbox records from default production views",
    "audit sandbox record creation and use"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    "sandbox_record",
    "sandbox_reason",
    "sandbox",
    "test customer",
    "production views",
    "customer_sandbox_badge_label"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "sandbox_record",
    "sandbox records",
    "test customer",
    "production loads",
    "exports",
    "invoices",
    "tenders",
    "customer notifications",
    "default production views",
    "customer_sandbox_record_policy_update",
    "customer_sandbox_record_blocked"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0251_customer_sandbox_record_policy.sql" "migration manifest missing sandbox policy migration"
Assert-Contains $rollback "0251_customer_sandbox_record_policy.sql" "rollback classification missing sandbox policy migration"
Assert-NotContains $tasks "Add customer sandbox record policy." "completed customer sandbox record policy task was not removed"

Write-Host "customer sandbox record policy contract verified"
