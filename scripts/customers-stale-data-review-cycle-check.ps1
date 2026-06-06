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
$migrationPath = Join-Path $Root "backend/migrations/0249_customer_stale_data_reviews.sql"
$featureDocPath = Join-Path $Root "docs/customers-stale-data-review-cycle.md"

if (-not (Test-Path $migrationPath)) { throw "missing customer stale data review migration" }
if (-not (Test-Path $featureDocPath)) { throw "missing customer stale data review documentation" }

$migration = Get-Content -Raw -Path $migrationPath
$featureDoc = Get-Content -Raw -Path $featureDocPath

foreach ($needle in @(
    "create table if not exists customer_stale_data_reviews",
    "customer_section text not null",
    "last_reviewed_at timestamptz",
    "next_review_at timestamptz not null",
    "review_status text not null",
    "owner_user_id uuid",
    "owner_group text",
    "customer_stale_data_reviews_unique",
    "customer_stale_data_reviews_due_idx",
    "customer_stale_data_reviews_customer_idx"
)) { Assert-Contains $migration $needle "missing migration contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/stale-data-reviews",
    "PUT /api/customers/:id/stale-data-reviews",
    "stale_data_reviews",
    "CustomerStaleDataReviewRecord",
    "CustomerStaleDataReviewRequest",
    "CustomerStaleDataReviewsRequest",
    "CustomerStaleDataReviewsResponse",
    "fetch_customer_stale_data_reviews",
    "replace_customer_stale_data_reviews",
    "validate_customer_stale_data_reviews_request",
    "customer_stale_data_review_policy_flags",
    "customer_stale_data_review_route_owner",
    "write_customer_stale_data_reviews_audit",
    "customer_stale_data_reviews_audit_event",
    "customer_stale_data_reviews_update",
    "customer_stale_data_reviews_query_failed",
    "customer_stale_data_reviews_update_failed",
    "customer_stale_data_reviews_audit_failed",
    "invalid_customer_stale_data_review_section",
    "invalid_customer_stale_data_review_date",
    "missing_customer_stale_data_review_owner",
    "duplicate_customer_stale_data_review",
    "too_many_customer_stale_data_reviews",
    "profile",
    "contacts",
    "billing rules",
    "service rules",
    "locations",
    "contracts",
    "route stale data reviews to account owners",
    "track review completion and next review date",
    "audit review outcomes"
)) { Assert-Contains $backend $needle "missing backend contract token $needle" }

foreach ($needle in @(
    '("stale-data-reviews", "Stale Reviews")',
    "stale_data_reviews: Vec<CustomerStaleDataReviewRecord>",
    "customer_stale_data_review_table_rows",
    "profile",
    "contacts",
    "billing rules",
    "service rules",
    "locations",
    "contracts",
    "account owner",
    "review completion",
    "next review date",
    "stale data"
)) { Assert-Contains $frontend $needle "missing frontend contract token $needle" }

foreach ($needle in @(
    "GET /api/customers/:id/stale-data-reviews",
    "PUT /api/customers/:id/stale-data-reviews",
    "stale_data_reviews",
    "profile",
    "contacts",
    "billing rules",
    "service rules",
    "locations",
    "contracts",
    "account owner",
    "review completion",
    "next review date",
    "customer_stale_data_reviews_update",
    "customer_stale_data_reviews_query_failed"
)) {
    Assert-Contains $routeDocs $needle "missing route documentation token $needle"
    Assert-Contains $apiRoutes $needle "missing apiroutes token $needle"
    Assert-Contains $featureDoc $needle "missing feature documentation token $needle"
}

Assert-Contains $manifest "0249_customer_stale_data_reviews.sql" "migration manifest missing stale data review migration"
Assert-Contains $rollback "0249_customer_stale_data_reviews.sql" "rollback classification missing stale data review migration"
Assert-NotContains $tasks "Add customer stale data review cycle." "completed customer stale data review task was not removed"
Assert-Contains $tasks "1. [ ] Add customer data ownership labels." "customers.md was not renumbered after removing task 1"

Write-Host "customer stale data review cycle contract verified"
