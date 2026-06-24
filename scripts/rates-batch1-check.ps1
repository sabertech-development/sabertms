$ErrorActionPreference = "Stop"

$repo = Split-Path -Parent $PSScriptRoot
$backend = Get-Content (Join-Path $repo "backend/src/api/finance_rates.rs") -Raw
$frontend = Get-Content (Join-Path $repo "frontend/src/page_frame.rs") -Raw
$styles = Get-Content (Join-Path $repo "frontend/styles.css") -Raw
$routes = Get-Content (Join-Path $repo "apiroutes.md") -Raw
$migrationPath = Join-Path $repo "backend/migrations/0413_finance_rate_saved_views.sql"

$requiredBackend = @(
  "GET /api/finance/rates/saved-views",
  "PUT /api/finance/rates/saved-views",
  "DELETE /api/finance/rates/saved-views/:view_id",
  "finance_rate_saved_view_list",
  "finance_rate_saved_view_upsert",
  "finance_rate_saved_view_delete",
  "finance_rate_saved_view_contract_context",
  "finance_rate_saved_view_redacted_filters",
  "finance_rate_saved_view_redacted_columns",
  "finance_rate_saved_view_filter_invalid",
  "finance_rates_mutation_user(&state, &headers, FINANCE_RATES_READ, true)"
)

$requiredFrontend = @(
  "rates-status-strip--compact",
  "rates-workflow-tabs",
  "rates-saved-view-control",
  "rates-dense-filter-grid",
  "rates-filter-actions",
  "active-filter-count",
  "Apply",
  "Clear",
  "Save View",
  "Reset View",
  "save_current_rate_saved_view",
  "clear_rate_filters",
  "reset_rate_saved_view",
  "/saved-views",
  "x-sabertms-csrf",
  "idempotency-key"
)

$requiredStyles = @(
  ".rates-status-strip--compact",
  ".rates-workflow-tabs",
  ".rates-saved-view-control",
  ".rates-dense-filter-grid",
  ".rates-filter-actions",
  ".active-filter-count"
)

$requiredRoutes = @(
  "GET /api/finance/rates/saved-views",
  "PUT /api/finance/rates/saved-views",
  "DELETE /api/finance/rates/saved-views/:view_id",
  "finance_rate_saved_view_upsert",
  "finance_rate_saved_view_delete",
  "x-sabertms-csrf: finance.v1",
  "idempotency-key",
  "0413_finance_rate_saved_views.sql"
)

foreach ($item in $requiredBackend) {
  if ($backend -notlike "*$item*") {
    throw "Missing backend Rates Batch 1 contract: $item"
  }
}

foreach ($item in $requiredFrontend) {
  if ($frontend -notlike "*$item*") {
    throw "Missing frontend Rates Batch 1 contract: $item"
  }
}

foreach ($item in $requiredStyles) {
  if ($styles -notlike "*$item*") {
    throw "Missing style Rates Batch 1 contract: $item"
  }
}

foreach ($item in $requiredRoutes) {
  if ($routes -notlike "*$item*") {
    throw "Missing apiroutes Rates Batch 1 contract: $item"
  }
}

if (!(Test-Path $migrationPath)) {
  throw "Missing saved-view migration: $migrationPath"
}

Write-Output "Rates Batch 1 static contract passed."
