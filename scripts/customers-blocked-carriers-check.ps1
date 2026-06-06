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
$migrationPath = Join-Path $Root "backend/migrations/0242_customer_blocked_carriers.sql"
$featureDocPath = Join-Path $Root "docs/customers-blocked-carriers.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer blocked carriers migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer blocked carriers documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_blocked_carriers",
    "carrier_id uuid not null",
    "block_reason text not null",
    "effective_date date not null",
    "expiration_date date",
    "approver_user_id uuid not null",
    "override_allowed boolean not null",
    "customer_blocked_carriers_company_customer_carrier_unique",
    "customer_blocked_carriers_active_idx"
)) {
    Assert-Contains $migration $needle "missing migration contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/blocked-carriers",
    "PUT /api/customers/:id/blocked-carriers",
    "blocked_carriers",
    "CustomerBlockedCarrierRecord",
    "CustomerBlockedCarriersRequest",
    "CustomerBlockedCarriersResponse",
    "fetch_customer_blocked_carriers",
    "replace_customer_blocked_carriers",
    "validate_customer_blocked_carriers_request",
    "customer_blocked_carrier_assignment_blockers",
    "customer_blocked_carrier_override_decision",
    "write_customer_blocked_carriers_audit",
    "customer_blocked_carriers_audit_event",
    "customer_blocked_carriers_update",
    "customer_blocked_carriers_query_failed",
    "customer_blocked_carriers_update_failed",
    "customer_blocked_carriers_audit_failed",
    "customer_blocked_carrier_override_required",
    "customer_blocked_carrier_override_not_allowed",
    "missing_customer_blocked_carrier_reason",
    "missing_customer_blocked_carrier_approver",
    "invalid_customer_blocked_carrier_date_range",
    "duplicate_customer_blocked_carrier",
    "too_many_customer_blocked_carriers"
)) {
    Assert-Contains $backend $needle "missing backend contract token $needle"
}

foreach ($needle in @(
    '("blocked-carriers", "Blocked Carriers")',
    "blocked_carriers: Vec<CustomerBlockedCarrierRecord>",
    "customer_blocked_carrier_table_rows",
    "blocked carriers",
    "override allowed",
    "override reason",
    "approver",
    "assignment blocked"
)) {
    Assert-Contains $frontend $needle "missing frontend contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/blocked-carriers",
    "PUT /api/customers/:id/blocked-carriers",
    "blocked_carriers",
    "blocked carriers",
    "reason",
    "effective date",
    "expiration date",
    "approver",
    "authorized override",
    "customer_blocked_carriers_update",
    "customer_blocked_carriers_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0242_customer_blocked_carriers.sql" "migration manifest missing blocked carriers migration"
Assert-Contains $rollback "0242_customer_blocked_carriers.sql" "rollback classification missing blocked carriers migration"
Assert-NotContains $tasks "Add customer blocked carriers." "completed customer blocked carriers task was not removed"
Assert-Contains $tasks "1. [ ] Add customer commodity profile." "customers.md was not renumbered after removing task 1"

Write-Host "customer blocked carriers contract verified"
