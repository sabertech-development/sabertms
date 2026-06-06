param()

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

function Read-RepoFile([string]$RelativePath) {
    Get-Content -Raw -Path (Join-Path $Root $RelativePath)
}

function Assert-Contains([string]$Content, [string]$Needle, [string]$Message) {
    if (-not $Content.Contains($Needle)) {
        throw $Message
    }
}

function Assert-NotContains([string]$Content, [string]$Needle, [string]$Message) {
    if ($Content.Contains($Needle)) {
        throw $Message
    }
}

$backend = Read-RepoFile "backend/src/api/customers.rs"
$frontend = Read-RepoFile "frontend/src/pages/customers.rs"
$routeDocs = Read-RepoFile "docs/customers-route-documentation.md"
$apiRoutes = Read-RepoFile "apiroutes.md"
$tasks = Read-RepoFile "customers.md"
$migrationPath = Join-Path $Root "backend/migrations/0241_customer_carrier_preferences.sql"
$featureDocPath = Join-Path $Root "docs/customers-carrier-preferences.md"
$manifest = Read-RepoFile "docs/migration-manifest.sha256"
$rollback = Read-RepoFile "docs/migration-rollback-classification.md"

if (-not (Test-Path $migrationPath)) {
    throw "missing customer carrier preferences migration"
}
if (-not (Test-Path $featureDocPath)) {
    throw "missing customer carrier preferences documentation"
}

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_carrier_preferences",
    "preferred_carrier_ids uuid[] not null",
    "backup_carrier_ids uuid[] not null",
    "customer_carrier_preferences_company_customer_unique",
    "sensitive_carrier_notes",
    "assignment_instructions",
    "apply_to_assignment",
    "customer_carrier_preferences_preferred_gin_idx",
    "customer_carrier_preferences_backup_gin_idx"
)) {
    Assert-Contains $migration $needle "missing migration contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/carrier-preferences",
    "PUT /api/customers/:id/carrier-preferences",
    "carrier_preferences",
    "CustomerCarrierPreferencesRecord",
    "CustomerCarrierPreferencesRequest",
    "CustomerCarrierPreferencesResponse",
    "fetch_customer_carrier_preferences",
    "upsert_customer_carrier_preferences",
    "validate_customer_carrier_preferences_request",
    "customer_carrier_preferences_assignment_summary",
    "customer_carrier_preferences_conflicts_for_assignment",
    "customer_carrier_preferences_sensitive_notes_allowed",
    "redact_customer_carrier_preferences_sensitive_notes",
    "write_customer_carrier_preferences_audit",
    "customer_carrier_preferences_audit_event",
    "customer_carrier_preferences_update",
    "customer_carrier_preferences_query_failed",
    "customer_carrier_preferences_update_failed",
    "customer_carrier_preferences_audit_failed",
    "customer_carrier_preference_sensitive_forbidden",
    "too_many_customer_carrier_preferences",
    "invalid_customer_carrier_preference"
)) {
    Assert-Contains $backend $needle "missing backend contract token $needle"
}

foreach ($needle in @(
    '("carrier-preferences", "Carrier Preferences")',
    "carrier_preferences: CustomerCarrierPreferencesRecord",
    "customer_carrier_preferences_table_rows",
    "preferred carriers",
    "backup carriers",
    "customer-specific carrier notes",
    "sensitive carrier notes",
    "assignment"
)) {
    Assert-Contains $frontend $needle "missing frontend contract token $needle"
}

foreach ($needle in @(
    "GET /api/customers/:id/carrier-preferences",
    "PUT /api/customers/:id/carrier-preferences",
    "carrier_preferences",
    "preferred carriers",
    "backup carriers",
    "customer-specific carrier notes",
    "sensitive carrier notes",
    "carrier assignment",
    "customer_carrier_preferences_update",
    "customer_carrier_preferences_query_failed",
    "customer_carrier_preference_sensitive_forbidden"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0241_customer_carrier_preferences.sql" "migration manifest missing carrier preferences migration"
Assert-Contains $rollback "0241_customer_carrier_preferences.sql" "rollback classification missing carrier preferences migration"
Assert-NotContains $tasks "Add customer carrier preferences." "completed customer carrier preferences task was not removed"
Assert-Contains $tasks "1. [ ] Add customer blocked carriers." "customers.md was not renumbered after removing task 1"

Write-Host "customer carrier preferences contract verified"
