$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Join-Path $root 'backend/src/api/ltl_orders.rs'
$frontend = Join-Path $root 'frontend/src/pages/ltl_orders.rs'
$apiRoutes = Join-Path $root 'apiroutes.md'
$tasks = Join-Path $root 'enterpriseproduction.md'
$packageJson = Join-Path $root 'package.json'
$migrationPermissions = Join-Path $root 'backend/migrations/0393_ltl_role_permission_provisioning.sql'
$migrationLifecycle = Join-Path $root 'backend/migrations/0394_ltl_quote_pickup_lifecycle.sql'
$smokeDoc = Join-Path $root 'docs/ltl-post-deploy-browser-smoke.md'
$smokeSpec = Join-Path $root 'e2e/ltl_post_deploy_smoke.spec.ts'
$smokeCheck = Join-Path $root 'scripts/ltl-post-deploy-browser-smoke-check.ps1'

function Assert-FileContains {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Batch 13 artifact: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if (-not $content.Contains($term)) {
            throw "Missing '$term' in $Path"
        }
    }
}

Assert-FileContains -Path $migrationPermissions -Terms @(
    'ltl_readonly',
    'ltl_operator',
    'ltl_dispatcher',
    'ltl_accounting',
    'ltl_claims',
    'ltl_integration',
    'ltl_admin',
    'ltl.orders.provider_operations',
    'ltl.orders.accounting_audit',
    'ltl.orders.dispute_management',
    'ltl.orders.closeout',
    'role_permissions_ltl_permission_idx',
    'Rollback: capture role_permissions'
)

Assert-FileContains -Path $migrationLifecycle -Terms @(
    'ltl_quote_lifecycle',
    'ltl_order_pickup_execution_events',
    'ltl_manual_quote_state_check',
    'requested',
    'converted',
    'appointment_link',
    'ltl_pickup_execution_timezone_not_blank',
    'Rollback: export tenant-scoped quote lifecycle rows'
)

Assert-FileContains -Path $backend -Terms @(
    'const LTL_ORDERS_PROVIDER_OPERATIONS',
    'const LTL_ORDERS_ACCOUNTING_AUDIT',
    'const LTL_ORDERS_DISPUTE_MANAGEMENT',
    'const LTL_ORDERS_CLOSEOUT',
    'request_ltl_quote',
    'compare_ltl_quotes',
    'list_ltl_quote_audit',
    'select_ltl_quote',
    'expire_ltl_quote',
    'reject_ltl_quote',
    'requote_ltl_quote',
    'convert_ltl_quote',
    'create_ltl_quote_lifecycle_transaction',
    'record_ltl_quote_selection_bridge',
    'request_ltl_pickup',
    'confirm_ltl_pickup',
    'record_ltl_pickup_dock_ready',
    'record_ltl_pickup_missed',
    'reschedule_ltl_pickup',
    'link_ltl_pickup_document',
    'create_ltl_pickup_exception',
    'create_ltl_pickup_manifest',
    'signoff_ltl_pickup',
    'record_ltl_pickup_dock_event',
    'link_ltl_pickup_appointment',
    'record_ltl_pickup_execution_transaction',
    'ltl_quote_provider_unavailable',
    'ltl_quote_customer_unapproved',
    'ltl_pickup_timezone_invalid',
    'ltl_pickup_confirmation_required',
    'POST /api/ltl/orders/:order_id/quotes/request',
    'GET /api/ltl/orders/:order_id/quotes/audit',
    'POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link'
)

Assert-FileContains -Path $frontend -Terms @(
    'LTL_ROLE_PERMISSION_PROFILES',
    'ltl_role_has_permission',
    'ltl_role_hides_action',
    'request_quote',
    'compare_quotes',
    'request_pickup',
    'confirm_pickup',
    'pickup_manifest',
    'pickup_signoff',
    'pickup_dock_event',
    'pickup_exception',
    'ltl_order_quote_request_route',
    'ltl_order_quote_audit_route',
    'ltl_order_pickup_appointment_link_route',
    'ltl_role_permission_profiles_hide_unsafe_actions_and_cover_batch13_routes'
)

Assert-FileContains -Path $smokeDoc -Terms @(
    'LTL_DEPLOYED_SMOKE_MODE=real',
    'LTL_SMOKE_ORDER_ID',
    'LTL_DEPLOYED_SMOKE_MUTATIONS=1',
    'provider health',
    'carrier invoice audit',
    'overcharge disputes',
    'closeout',
    'acceptance gate',
    'unredacted credentials'
)

Assert-FileContains -Path $smokeSpec -Terms @(
    'deployedMode',
    'verifyDeployedBackendSmoke',
    'requiredDeployedSmokeRoutes',
    'LTL_DEPLOYED_SMOKE_MODE',
    'LTL_DEPLOYED_SMOKE_MUTATIONS',
    'LTL_SMOKE_ORDER_ID',
    'POST /api/ltl/orders/:order_id/pickup/request',
    'GET /api/ltl/orders/:order_id/carrier-invoice-audit',
    'GET /api/ltl/orders/:order_id/overcharge-disputes',
    'GET /api/ltl/orders/:order_id/closeout-checklist'
)

Assert-FileContains -Path $smokeCheck -Terms @(
    'LTL_DEPLOYED_SMOKE_MODE=real',
    'verifyDeployedBackendSmoke',
    'GET /api/ltl/orders/:order_id/carrier-invoice-audit'
)

Assert-FileContains -Path $apiRoutes -Terms @(
    'LTL Batch 13 role permission provisioning',
    'backend/migrations/0393_ltl_role_permission_provisioning.sql',
    'backend/migrations/0394_ltl_quote_pickup_lifecycle.sql',
    'POST /api/ltl/orders/:order_id/quotes/request',
    'GET /api/ltl/orders/:order_id/quotes/audit',
    'POST /api/ltl/orders/quotes/:quote_id/convert',
    'POST /api/ltl/orders/:order_id/pickup/request',
    'POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link',
    'LTL_DEPLOYED_SMOKE_MODE=real',
    'ltl.orders.provider_operations',
    'ltl.orders.accounting_audit',
    'ltl.orders.dispute_management',
    'ltl.orders.closeout'
)

Assert-FileContains -Path $packageJson -Terms @('test:ltl:batch13')

$taskContent = Get-Content -LiteralPath $tasks -Raw
foreach ($forbidden in @('Batch 13 - LTL permissions', '404. [ ]', '405. [ ]', '406. [ ]', '407. [ ]')) {
    if ($taskContent.Contains($forbidden)) {
        throw "Completed Batch 13 task marker still present in enterpriseproduction.md: $forbidden"
    }
}

foreach ($path in @($backend, $frontend, $smokeDoc, $smokeSpec)) {
    $content = Get-Content -LiteralPath $path -Raw
    foreach ($forbidden in @('password=', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
        if ($content.ToLowerInvariant().Contains($forbidden)) {
            throw "Forbidden credential marker '$forbidden' found in $path"
        }
    }
}

Write-Host 'LTL Batch 13 permissions, smoke, quote lifecycle, and pickup execution check passed.'
