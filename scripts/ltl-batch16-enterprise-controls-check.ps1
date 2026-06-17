$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Join-Path $root 'backend/src/api/ltl_orders.rs'
$frontend = Join-Path $root 'frontend/src/pages/ltl_orders.rs'
$apiRoutes = Join-Path $root 'apiroutes.md'
$tasks = Join-Path $root 'enterpriseproduction.md'
$packageJson = Join-Path $root 'package.json'
$migration = Join-Path $root 'backend/migrations/0396_ltl_batch16_enterprise_controls.sql'
$classification = Join-Path $root 'docs/migration-rollback-classification.md'
$manifest = Join-Path $root 'docs/migration-manifest.sha256'

function Assert-FileContains {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Batch 16 artifact: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if (-not $content.Contains($term)) {
            throw "Missing '$term' in $Path"
        }
    }
}

function Assert-FileDoesNotContain {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if ($content.Contains($term)) {
            throw "Unexpected remaining Batch 16 task marker '$term' in $Path"
        }
    }
}

Assert-FileContains -Path $migration -Terms @(
    'ltl_enterprise_controls',
    "control_domain in ('liability', 'notification', 'margin', 'data_quality', 'closeout', 'freeze')",
    "'previewed'",
    "'remediated'",
    "'closed'",
    'ltl_enterprise_controls_order_duplicate_uidx',
    'ltl_enterprise_controls_global_duplicate_uidx',
    'Rollback: export tenant-scoped ltl_enterprise_controls rows'
)

Assert-FileContains -Path $backend -Terms @(
    'get_ltl_insurance_liability',
    'record_ltl_insurance_liability',
    'approve_ltl_insurance_liability',
    'update_ltl_declared_value',
    'update_ltl_carrier_liability',
    'get_ltl_claim_exposure',
    'approve_ltl_settlement',
    'update_ltl_restricted_commodities',
    'get_ltl_high_value_controls',
    'approve_ltl_high_value_controls',
    'create_ltl_carrier_communication',
    'record_ltl_carrier_communication_response',
    'create_ltl_customer_notification',
    'preview_ltl_customer_notification',
    'create_ltl_provider_notification',
    'retry_ltl_notification',
    'list_ltl_notification_audit',
    'get_ltl_margin_controls',
    'approve_ltl_margin_controls',
    'record_ltl_margin_exception',
    'get_ltl_restricted_rates_visibility',
    'record_ltl_margin_export_redaction',
    'get_ltl_data_quality_dashboard',
    'review_ltl_data_quality_bulk',
    'remediate_ltl_data_quality_issue',
    'get_ltl_provider_readiness',
    'get_ltl_accounting_readiness',
    'get_ltl_route_mismatches',
    'get_ltl_stale_events',
    'get_ltl_missing_evidence',
    'get_ltl_release_blockers',
    'get_ltl_closeout_checklist',
    'execute_ltl_closeout',
    'override_ltl_closeout',
    'reopen_ltl_closeout',
    'get_ltl_global_freeze_readiness',
    'get_ltl_order_freeze_readiness',
    'record_ltl_enterprise_control_transaction',
    'ltl_enterprise_control_blockers',
    'ltl_enterprise_redacted_fields',
    'ltl_liability_approval_required',
    'ltl_notification_duplicate',
    'ltl_margin_redaction_required',
    'ltl_data_quality_remediation_required',
    'ltl_closeout_not_ready',
    'ltl_freeze_readiness_blocked'
)

Assert-FileContains -Path $frontend -Terms @(
    'LTL_ORDER_PROVIDER_NOTIFICATIONS_ROUTE_SUFFIX',
    'LTL_ORDER_DATA_QUALITY_ROUTE_SUFFIX',
    'LTL_ORDER_CLOSEOUT_CHECKLIST_ROUTE_SUFFIX',
    'LTL_ORDER_FREEZE_READINESS_ROUTE_SUFFIX',
    'ltl_order_declared_value_route',
    'ltl_order_provider_notifications_route',
    'ltl_order_notification_retry_route',
    'ltl_order_margin_export_redaction_route',
    'ltl_order_data_quality_bulk_review_route',
    'ltl_order_provider_readiness_route',
    'ltl_order_closeout_override_route',
    'ltl_order_detail_freeze_readiness_route',
    'ltl_batch16_enterprise_route_coverage',
    'ltl_batch16_enterprise_stable_errors',
    'ltl_batch16_enterprise_redacted_fields',
    'ltl_batch16_enterprise_controls_cover_liability_notification_margin_quality_closeout_and_freeze_routes'
)

Assert-FileContains -Path $apiRoutes -Terms @(
    'LTL Batch 16 enterprise controls APIs are implemented',
    'GET/POST /api/ltl/orders/:order_id/insurance-liability',
    'POST /api/ltl/orders/:order_id/provider-notifications',
    'GET/PATCH /api/ltl/orders/:order_id/margin-controls',
    'GET /api/ltl/orders/data-quality',
    'POST /api/ltl/orders/:order_id/closeout/manager-override',
    'GET /api/ltl/orders/freeze-readiness',
    'ltl.orders.notifications',
    'ltl.orders.accounting_audit',
    'ltl_enterprise_controls',
    'ltl_freeze_readiness_blocked',
    'raw provider payloads'
)

Assert-FileContains -Path $classification -Terms @(
    'backend/migrations/0396_ltl_batch16_enterprise_controls.sql',
    'required before LTL Batch 16 enterprise controls deploy'
)

Assert-FileContains -Path $manifest -Terms @(
    'backend/migrations/0396_ltl_batch16_enterprise_controls.sql'
)

Assert-FileContains -Path $packageJson -Terms @(
    '"test:ltl:batch16": "powershell -ExecutionPolicy Bypass -File scripts/ltl-batch16-enterprise-controls-check.ps1"'
)

Assert-FileDoesNotContain -Path $tasks -Terms @(
    'Batch 16 - LTL liability',
    '419. [ ] Add LTL insurance',
    '420. [ ] Add LTL carrier communication',
    '421. [ ] Add LTL margin controls',
    '422. [ ] Add LTL data quality dashboard',
    '423. [ ] Add LTL financial closeout'
)

Write-Host 'LTL Batch 16 enterprise controls checks passed.'
