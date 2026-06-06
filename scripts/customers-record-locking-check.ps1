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
$migrationPath = Join-Path $Root "backend/migrations/0248_customer_record_lock_conflicts.sql"
$featureDocPath = Join-Path $Root "docs/customers-record-locking.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer record locking migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer record locking documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_record_lock_conflicts",
    "customer_section text not null",
    "expected_updated_at timestamptz",
    "latest_updated_at timestamptz not null",
    "attempted_version jsonb not null",
    "current_version jsonb not null",
    "customer_record_lock_conflicts_customer_idx",
    "customer_record_lock_conflicts_section_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "CustomerRecordLock",
    "CustomerRecordLockConflictResponse",
    "CustomerRecordLockConflictValues",
    "expected_updated_at",
    "customer_record_lock_conflict",
    "customer_record_lock_conflict_audit_failed",
    "customer_record_lock_conflict_query_failed",
    "customer_record_lock_conflict_preserved",
    "detect_customer_record_lock_conflict",
    "preserve_customer_record_lock_conflict",
    "customer_record_lock_current_snapshot",
    "customer_profile_record_lock_conflict",
    "customer_contacts_record_lock_conflict",
    "customer_locations_record_lock_conflict",
    "customer_billing_rules_record_lock_conflict",
    "customer_service_rules_record_lock_conflict",
    "customer_tender_rules_record_lock_conflict",
    "customer_contracts_record_lock_conflict",
    "warn operators before overwriting newer data",
    "preserve both versions"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    "record_lock",
    "CustomerRecordLock",
    "record locking",
    "concurrent edits",
    "expected_updated_at",
    "newer data",
    "preserve both versions",
    "customer_record_lock_conflict"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "record locking",
    "concurrent edits",
    "customer profile",
    "contacts",
    "locations",
    "billing rules",
    "service rules",
    "tender rules",
    "contracts",
    "expected_updated_at",
    "warn operators before overwriting newer data",
    "preserve both versions",
    "customer_record_lock_conflict",
    "customer_record_lock_conflict_preserved"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0248_customer_record_lock_conflicts.sql" "migration manifest missing record locking migration"
Assert-Contains $rollback "0248_customer_record_lock_conflicts.sql" "rollback classification missing record locking migration"
Assert-NotContains $tasks "Add customer record locking behavior." "completed customer record locking task was not removed"
Assert-Contains $tasks "1. [ ] Add customer stale data review cycle." "customers.md was not renumbered after removing task 1"

Write-Host "customer record locking contract verified"
