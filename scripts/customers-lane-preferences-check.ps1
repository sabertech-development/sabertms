Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$backend = Join-Path $root "backend/src/api/customers.rs"
$frontend = Join-Path $root "frontend/src/pages/customers.rs"
$migration = Join-Path $root "backend/migrations/0240_customer_lane_preferences.sql"
$routeDocs = Join-Path $root "docs/customers-route-documentation.md"
$apiRoutes = Join-Path $root "apiroutes.md"
$featureDocs = Join-Path $root "docs/customers-lane-preferences.md"
$rollback = Join-Path $root "docs/migration-rollback-classification.md"
$manifest = Join-Path $root "docs/migration-manifest.sha256"
$tasks = Join-Path $root "customers.md"

function Require-Text {
    param([string]$Path, [string]$Pattern, [string]$Label)
    $content = Get-Content $Path -Raw
    if (-not $content.Contains($Pattern)) {
        throw "$Label missing '$Pattern' in $Path"
    }
}

function Require-Regex {
    param([string]$Path, [string]$Pattern, [string]$Label)
    $content = Get-Content $Path -Raw
    if (-not [regex]::IsMatch($content, $Pattern, "Singleline")) {
        throw "$Label missing pattern '$Pattern' in $Path"
    }
}

Require-Text $migration "create table if not exists customer_lane_preferences" "migration table"
Require-Text $migration "preferred_lanes text[] not null default '{}'" "migration preferred lanes"
Require-Text $migration "restricted_lanes text[] not null default '{}'" "migration restricted lanes"
Require-Text $migration "preferred_equipment text[] not null default '{}'" "migration preferred equipment"
Require-Text $migration "service_expectations text" "migration service expectations"
Require-Text $migration "special_instructions text" "migration special instructions"
Require-Text $migration "apply_to_new_load boolean not null default true" "migration new load flag"
Require-Text $migration "apply_to_tender boolean not null default true" "migration tender flag"
Require-Text $migration "customer_lane_preferences_company_customer_unique" "migration unique constraint"

Require-Text $backend '"/:id/lane-preferences"' "backend route registration"
Require-Text $backend "CustomerLanePreferencesRecord" "backend record"
Require-Text $backend "CustomerLanePreferencesRequest" "backend request"
Require-Text $backend "CustomerLanePreferencesResponse" "backend response"
Require-Text $backend "pub lane_preferences: CustomerLanePreferencesRecord" "backend detail response field"
Require-Text $backend "fetch_customer_lane_preferences" "backend fetch"
Require-Text $backend "upsert_customer_lane_preferences" "backend upsert"
Require-Text $backend "validate_customer_lane_preferences_request" "backend validation"
Require-Text $backend "customer_lane_preferences_conflicts_for_new_load" "backend New Load conflicts"
Require-Text $backend "customer_lane_preferences_conflicts_for_tender" "backend tender conflicts"
Require-Text $backend "customer_lane_preferences_audit_event" "backend audit event"
Require-Text $backend "write_customer_lane_preferences_audit" "backend audit write"
Require-Text $backend "customer_lane_preferences_update" "backend audit operation"
Require-Text $backend "customer_lane_preferences_query_failed" "backend query error"
Require-Text $backend "customer_lane_preferences_update_failed" "backend update error"
Require-Text $backend "customer_lane_preferences_audit_failed" "backend audit error"
Require-Text $backend "customer_lane_preferences_contract_stores_conflicts_and_audits" "backend contract test"

Require-Text $frontend "CustomerLanePreferencesRecord" "frontend record"
Require-Text $frontend "lane_preferences: CustomerLanePreferencesRecord" "frontend detail field"
Require-Text $frontend '("lane-preferences", "Lane Preferences")' "frontend tab"
Require-Text $frontend "customer_lane_preferences_table_rows" "frontend table"
Require-Text $frontend "preferred lanes" "frontend preferred lanes"
Require-Text $frontend "restricted lanes" "frontend restricted lanes"
Require-Text $frontend "preferred equipment" "frontend preferred equipment"
Require-Text $frontend "service expectations" "frontend service expectations"
Require-Text $frontend "special instructions" "frontend special instructions"
Require-Text $frontend "New Load" "frontend New Load"
Require-Text $frontend "Tender" "frontend tender"

Require-Text $featureDocs "Lane Preferences" "feature docs title"
Require-Text $featureDocs "lane_preferences" "feature docs response field"
Require-Text $featureDocs "preferred lanes" "feature docs preferred lanes"
Require-Text $featureDocs "restricted lanes" "feature docs restricted lanes"
Require-Text $featureDocs "preferred equipment" "feature docs preferred equipment"
Require-Text $featureDocs "service expectations" "feature docs service expectations"
Require-Text $featureDocs "special instructions" "feature docs special instructions"
Require-Text $featureDocs "New Load" "feature docs New Load"
Require-Text $featureDocs "tender workflows" "feature docs tender workflows"
Require-Text $featureDocs "conflicts before load creation" "feature docs conflicts"
Require-Text $featureDocs "audit preference changes" "feature docs audit"

Require-Text $routeDocs "lane_preferences" "route docs detail field"
Require-Text $routeDocs "GET /api/customers/:id/lane-preferences" "route docs GET"
Require-Text $routeDocs "PUT /api/customers/:id/lane-preferences" "route docs PUT"
Require-Text $routeDocs "customer_lane_preferences_query_failed" "route docs query error"
Require-Text $routeDocs "customer_lane_preferences_update_failed" "route docs update error"
Require-Text $apiRoutes "Customer lane preferences" "apiroutes summary"
Require-Text $apiRoutes "conflicts before load creation" "apiroutes conflicts"
Require-Text $rollback "0240_customer_lane_preferences.sql" "rollback classification"
Require-Text $rollback "Preserve tenant-scoped preferred lanes" "rollback preservation"
Require-Text $manifest "0240_customer_lane_preferences.sql" "migration manifest"

Require-Regex $tasks "(?m)^1\. \[ \] Add customer carrier preferences\." "customers.md renumbered next task"
if ((Get-Content $tasks -Raw).Contains("Add customer lane preferences")) {
    throw "customers.md still contains completed lane preferences task"
}

Write-Host "Customer lane preferences contract checks passed."
