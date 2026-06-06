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
$migrationPath = Join-Path $Root "backend/migrations/0244_customer_restricted_commodities.sql"
$featureDocPath = Join-Path $Root "docs/customers-restricted-commodities.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer restricted commodities migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer restricted commodities documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_restricted_commodities",
    "commodity_name text not null",
    "restriction_type text not null",
    "handling_rule text not null",
    "approval_required boolean not null",
    "override_allowed boolean not null",
    "customer_restricted_commodities_company_customer_name_unique",
    "customer_restricted_commodities_active_idx"
)) {
    Assert-Contains $migration $needle "missing migration contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/restricted-commodities",
    "PUT /api/customers/:id/restricted-commodities",
    "restricted_commodities",
    "CustomerRestrictedCommodityRecord",
    "CustomerRestrictedCommoditiesRequest",
    "CustomerRestrictedCommoditiesResponse",
    "fetch_customer_restricted_commodities",
    "replace_customer_restricted_commodities",
    "validate_customer_restricted_commodities_request",
    "customer_restricted_commodity_decisions_for_new_load",
    "customer_restricted_commodity_override_decision",
    "write_customer_restricted_commodities_audit",
    "customer_restricted_commodities_audit_event",
    "customer_restricted_commodities_update",
    "customer_restricted_commodities_query_failed",
    "customer_restricted_commodities_update_failed",
    "customer_restricted_commodities_audit_failed",
    "customer_restricted_commodity_blocked",
    "customer_restricted_commodity_approval_required",
    "customer_restricted_commodity_override_required",
    "customer_restricted_commodity_override_not_allowed",
    "missing_customer_restricted_commodity_name",
    "missing_customer_restricted_commodity_handling_rule",
    "invalid_customer_restricted_commodity_type",
    "duplicate_customer_restricted_commodity",
    "too_many_customer_restricted_commodities"
)) {
    Assert-Contains $backend $needle "missing backend contract token $needle"
}

foreach ($needle in @(
    '("restricted-commodities", "Restricted Commodities")',
    "restricted_commodities: Vec<CustomerRestrictedCommodityRecord>",
    "customer_restricted_commodity_table_rows",
    "prohibited commodities",
    "restricted commodity handling rules",
    "New Load",
    "approval required",
    "override"
)) {
    Assert-Contains $frontend $needle "missing frontend contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/restricted-commodities",
    "PUT /api/customers/:id/restricted-commodities",
    "restricted_commodities",
    "prohibited commodities",
    "restricted commodity handling rules",
    "New Load",
    "approval",
    "override",
    "customer_restricted_commodities_update",
    "customer_restricted_commodities_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0244_customer_restricted_commodities.sql" "migration manifest missing restricted commodities migration"
Assert-Contains $rollback "0244_customer_restricted_commodities.sql" "rollback classification missing restricted commodities migration"
Assert-NotContains $tasks "Add customer restricted commodities." "completed customer restricted commodities task was not removed"
Assert-Contains $tasks "1. [ ] Add customer change approval matrix." "customers.md was not renumbered after removing task 1"

Write-Host "customer restricted commodities contract verified"
