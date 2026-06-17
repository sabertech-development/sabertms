$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/ltl_orders.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/ltl_orders.rs'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$EnterprisePath = Join-Path $Root 'enterpriseproduction.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0392_ltl_saved_views.sql'
$ManifestPath = Join-Path $Root 'docs/migration-manifest.sha256'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'
$PackagePath = Join-Path $Root 'package.json'

foreach ($Path in @(
    $BackendPath,
    $FrontendPath,
    $RoutesPath,
    $EnterprisePath,
    $MigrationPath,
    $ManifestPath,
    $RollbackPath,
    $PackagePath
)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing LTL Batch 12 artifact: $Path"
    }
}

$Backend = Get-Content -LiteralPath $BackendPath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Enterprise = Get-Content -LiteralPath $EnterprisePath -Raw
$Migration = Get-Content -LiteralPath $MigrationPath -Raw
$Manifest = Get-Content -LiteralPath $ManifestPath -Raw
$Rollback = Get-Content -LiteralPath $RollbackPath -Raw
$PackageJson = Get-Content -LiteralPath $PackagePath -Raw

function Assert-Contains($Content, $Term, $Label) {
    if ($Content.IndexOf($Term, [StringComparison]::Ordinal) -lt 0) {
        throw "$Label missing required term: $Term"
    }
}

function Assert-NotContains($Content, $Term, $Label) {
    if ($Content.IndexOf($Term, [StringComparison]::Ordinal) -ge 0) {
        throw "$Label still contains completed Batch 12 term: $Term"
    }
}

foreach ($Term in @(
    '.route("/orders/rates", post(rate_ltl_orders))',
    '.route("/orders/export", get(export_ltl_orders))',
    'get(list_ltl_saved_views).put(upsert_ltl_saved_view)',
    'get(get_ltl_saved_view).delete(delete_ltl_saved_view)',
    '.route("/orders/bulk", post(apply_ltl_bulk_action))',
    '.route("/orders/bulk/export", post(export_ltl_bulk_orders))',
    '.route("/orders/bulk/print", post(print_ltl_bulk_orders))',
    'get(get_ltl_production_acceptance)',
    'post(signoff_ltl_production_acceptance)',
    '.route("/orders/:order_id/cancel", post(cancel_ltl_order))',
    'post(create_ltl_billing_handoff)',
    'get(list_ltl_claims).post(create_ltl_claim)',
    'patch(update_ltl_claim)',
    'post(attach_ltl_claim_document)',
    'get(list_ltl_exceptions).post(create_ltl_exception)',
    'post(escalate_ltl_exception)',
    'post(resolve_ltl_exception)',
    'async fn rate_ltl_orders',
    'async fn cancel_ltl_order',
    'async fn create_ltl_billing_handoff',
    'async fn list_ltl_claims',
    'async fn create_ltl_claim',
    'async fn update_ltl_claim',
    'async fn attach_ltl_claim_document',
    'async fn list_ltl_exceptions',
    'async fn create_ltl_exception',
    'async fn escalate_ltl_exception',
    'async fn resolve_ltl_exception',
    'async fn export_ltl_orders',
    'async fn list_ltl_saved_views',
    'async fn upsert_ltl_saved_view',
    'async fn delete_ltl_saved_view',
    'async fn apply_ltl_bulk_action',
    'async fn export_ltl_bulk_orders',
    'async fn print_ltl_bulk_orders',
    'async fn get_ltl_production_acceptance',
    'async fn signoff_ltl_production_acceptance',
    'ltl_idempotency_claim',
    'ltl_require_csrf',
    'insert_ltl_audit_event',
    'ltl_write_global_audit_event',
    'ltl.orders.cancel',
    'ltl.orders.billing',
    'ltl.orders.claims',
    'ltl.orders.exceptions',
    'ltl.orders.export',
    'ltl_rating_source_unavailable',
    'ltl_billing_handoff_blocked',
    'ltl_claim_document_required',
    'ltl_exception_type_invalid',
    'ltl_bulk_action_invalid',
    'ltl_acceptance_release_blocker'
)) {
    Assert-Contains $Backend $Term 'backend/src/api/ltl_orders.rs'
}

foreach ($Term in @(
    'ltl_order_rating_route()',
    'ltl_order_cancel_route(&order.id)',
    'ltl_order_billing_handoff_route(&order.id)',
    'ltl_order_claims_route(&order.id)',
    'ltl_order_exceptions_route(&order.id)',
    'ltl_order_bulk_export_route()',
    'ltl_order_bulk_print_route()',
    '"rate_order"',
    '"cancel_order"',
    '"billing_handoff"',
    '"create_claim"',
    '"create_exception"',
    '"bulk_export"',
    '"bulk_print"',
    'ltl_operator_action_workflows_post_to_real_execution_routes_with_csrf_and_idempotency',
    'LTL mounted core Batch 12 APIs'
)) {
    Assert-Contains $Frontend $Term 'frontend/src/pages/ltl_orders.rs'
}

foreach ($Term in @(
    'LTL mounted core Batch 12 APIs',
    'POST /api/ltl/orders/rates',
    'POST /api/ltl/orders/:order_id/cancel',
    'POST /api/ltl/orders/:order_id/billing-handoff',
    'GET /api/ltl/orders/:order_id/claims',
    'POST /api/ltl/orders/:order_id/claims',
    'PATCH /api/ltl/orders/:order_id/claims/:claim_id',
    'POST /api/ltl/orders/:order_id/claims/:claim_id/documents',
    'GET /api/ltl/orders/:order_id/exceptions',
    'POST /api/ltl/orders/:order_id/exceptions',
    'POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations',
    'POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution',
    'GET /api/ltl/orders/export',
    'GET /api/ltl/orders/saved-views',
    'PUT /api/ltl/orders/saved-views',
    'GET /api/ltl/orders/saved-views/:view_id',
    'DELETE /api/ltl/orders/saved-views/:view_id',
    'POST /api/ltl/orders/bulk',
    'POST /api/ltl/orders/bulk/export',
    'POST /api/ltl/orders/bulk/print',
    'GET /api/ltl/orders/production-acceptance',
    'POST /api/ltl/orders/production-acceptance/signoff',
    'backend/migrations/0392_ltl_saved_views.sql',
    'ltl_saved_view_filter_invalid',
    'ltl_export_format_invalid',
    'ltl_acceptance_release_blocker'
)) {
    Assert-Contains $Routes $Term 'apiroutes.md'
}

foreach ($Term in @(
    'ltl_order_saved_views',
    'company_name text not null',
    'owner_key text not null',
    'view_id text not null',
    'filters jsonb not null',
    'columns jsonb not null',
    'ltl_saved_views_unique_key',
    'ltl_saved_views_user_unique_idx',
    'ltl_saved_views_company_unique_idx',
    'ltl_saved_views_company_role_idx'
)) {
    Assert-Contains $Migration $Term 'backend/migrations/0392_ltl_saved_views.sql'
}

Assert-Contains $Manifest 'backend/migrations/0392_ltl_saved_views.sql' 'docs/migration-manifest.sha256'
Assert-Contains $Rollback 'backend/migrations/0392_ltl_saved_views.sql' 'docs/migration-rollback-classification.md'
Assert-Contains $PackageJson 'test:ltl:batch12' 'package.json'
Assert-Contains $PackageJson 'scripts/ltl-batch12-mounted-core-check.ps1' 'package.json'

foreach ($Term in @(
    'Batch 12 - LTL mounted core API completion and route contract',
    '395. [ ]',
    '396. [ ]',
    '397. [ ]',
    '398. [ ]',
    '399. [ ]',
    '400. [ ]',
    '401. [ ]',
    '402. [ ]',
    '403. [ ]'
)) {
    Assert-NotContains $Enterprise $Term 'enterpriseproduction.md'
}

Write-Output 'LTL Batch 12 mounted core API validation passed.'
