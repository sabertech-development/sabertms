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
$migrationPath = Join-Path $Root "backend/migrations/0243_customer_commodity_profiles.sql"
$featureDocPath = Join-Path $Root "docs/customers-commodity-profile.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer commodity profile migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer commodity profile documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_commodity_profiles",
    "common_commodities text[] not null",
    "handling_requirements text[] not null",
    "temperature_min_f numeric",
    "temperature_max_f numeric",
    "hazmat_required boolean not null",
    "high_value_risk boolean not null",
    "packaging_notes text",
    "carrier_compliance_requirement_keys text[] not null",
    "document_requirement_types text[] not null",
    "apply_to_new_load boolean not null",
    "customer_commodity_profiles_company_customer_unique"
)) {
    Assert-Contains $migration $needle "missing migration contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/commodity-profile",
    "PUT /api/customers/:id/commodity-profile",
    "commodity_profile",
    "CustomerCommodityProfileRecord",
    "CustomerCommodityProfileRequest",
    "CustomerCommodityProfileResponse",
    "fetch_customer_commodity_profile",
    "upsert_customer_commodity_profile",
    "validate_customer_commodity_profile_request",
    "customer_commodity_profile_new_load_defaults",
    "customer_commodity_profile_carrier_compliance_links",
    "customer_commodity_profile_document_requirement_links",
    "write_customer_commodity_profile_audit",
    "customer_commodity_profile_audit_event",
    "customer_commodity_profile_update",
    "customer_commodity_profile_query_failed",
    "customer_commodity_profile_update_failed",
    "customer_commodity_profile_audit_failed",
    "invalid_customer_commodity_temperature_range",
    "too_many_customer_commodity_profile_values"
)) {
    Assert-Contains $backend $needle "missing backend contract token $needle"
}

foreach ($needle in @(
    '("commodity-profile", "Commodity Profile")',
    "commodity_profile: CustomerCommodityProfileRecord",
    "customer_commodity_profile_table_rows",
    "common commodities",
    "handling requirements",
    "temperature requirements",
    "hazmat",
    "value risk",
    "packaging notes",
    "New Load defaults",
    "carrier compliance",
    "document requirements"
)) {
    Assert-Contains $frontend $needle "missing frontend contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/commodity-profile",
    "PUT /api/customers/:id/commodity-profile",
    "commodity_profile",
    "common commodities",
    "handling requirements",
    "temperature requirements",
    "hazmat state",
    "value risk",
    "packaging notes",
    "New Load",
    "carrier compliance",
    "document requirements",
    "customer_commodity_profile_update",
    "customer_commodity_profile_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0243_customer_commodity_profiles.sql" "migration manifest missing commodity profile migration"
Assert-Contains $rollback "0243_customer_commodity_profiles.sql" "rollback classification missing commodity profile migration"
Assert-NotContains $tasks "Add customer commodity profile." "completed customer commodity profile task was not removed"
Assert-Contains $tasks "1. [ ] Add customer restricted commodities." "customers.md was not renumbered after removing task 1"

Write-Host "customer commodity profile contract verified"
