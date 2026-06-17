$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Join-Path $root 'backend/src/api/ltl_orders.rs'
$frontend = Join-Path $root 'frontend/src/pages/ltl_orders.rs'
$apiRoutes = Join-Path $root 'apiroutes.md'
$tasks = Join-Path $root 'enterpriseproduction.md'
$packageJson = Join-Path $root 'package.json'
$migration = Join-Path $root 'backend/migrations/0397_ltl_batch15a_billing_controls.sql'
$classification = Join-Path $root 'docs/migration-rollback-classification.md'
$manifest = Join-Path $root 'docs/migration-manifest.sha256'

function Assert-FileContains {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required Batch 15A artifact: $Path"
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
            throw "Unexpected remaining Batch 15A task marker '$term' in $Path"
        }
    }
}

Assert-FileContains -Path $migration -Terms @(
    'ltl_accessorial_controls',
    'ltl_customer_billing_controls',
    "'guaranteed_service_failure'",
    "'manual'",
    "billing_handoff_state in ('not_ready', 'ready', 'handed_off', 'blocked')",
    "billing_terms is null or billing_terms in ('prepaid', 'collect', 'third_party')",
    "control_type in (",
    'ltl_accessorial_controls_duplicate_uidx',
    'ltl_customer_billing_controls_duplicate_uidx',
    'Rollback: export tenant-scoped ltl_accessorial_controls'
)

Assert-FileContains -Path $backend -Terms @(
    'list_ltl_accessorial_controls',
    'create_ltl_accessorial_control',
    'approve_ltl_accessorial_control',
    'reject_ltl_accessorial_control',
    'dispute_ltl_accessorial_control',
    'upload_ltl_accessorial_evidence',
    'record_ltl_accessorial_provider_evidence',
    'get_ltl_accessorial_customer_visible',
    'handoff_ltl_accessorial_billing',
    'get_ltl_third_party_billing',
    'upsert_ltl_third_party_billing',
    'validate_ltl_third_party_billing',
    'approve_ltl_billing_account',
    'override_ltl_billing_terms',
    'upsert_ltl_customer_billing_rule',
    'upsert_ltl_tax_surcharge_rule',
    'upsert_ltl_currency_rule',
    'upsert_ltl_billing_contact',
    'record_ltl_accessorial_control_transaction',
    'record_ltl_billing_control_transaction',
    'ltl_customer_billing_handoff_blockers_from_rows',
    'ltl_accessorial_provider_payload_forbidden',
    'ltl_accessorial_billing_handoff_blocked',
    'ltl_billing_customer_authorization_required',
    'ltl_billing_override_reason_required',
    'ltl_customer_billing_duplicate',
    'fetch_ltl_billing_controls_for_update',
    'fetch_ltl_billing_controls(db, &company_name, order_id, None)'
)

Assert-FileContains -Path $backend -Terms @(
    '"/orders/:order_id/accessorials"',
    '"/orders/:order_id/accessorials/:accessorial_id/approve"',
    '"/orders/:order_id/accessorials/:accessorial_id/reject"',
    '"/orders/:order_id/accessorials/:accessorial_id/dispute"',
    '"/orders/:order_id/accessorials/:accessorial_id/evidence"',
    '"/orders/:order_id/accessorials/:accessorial_id/provider-evidence"',
    '"/orders/:order_id/accessorials/:accessorial_id/customer-visible"',
    '"/orders/:order_id/accessorials/:accessorial_id/billing-handoff"',
    '"/orders/:order_id/third-party-billing"',
    '"/orders/:order_id/third-party-billing/validate"',
    '"/orders/:order_id/third-party-billing/account-approval"',
    '"/orders/:order_id/third-party-billing/terms-override"',
    '"/orders/:order_id/customer-billing-rules"',
    '"/orders/:order_id/customer-billing-rules/tax-surcharge"',
    '"/orders/:order_id/customer-billing-rules/currency"',
    '"/orders/:order_id/customer-billing-rules/contact"'
)

Assert-FileContains -Path $frontend -Terms @(
    'LTL_ORDER_ACCESSORIALS_ROUTE_SUFFIX',
    'LTL_ORDER_CUSTOMER_BILLING_RULES_ROUTE_SUFFIX',
    'ltl_order_accessorial_approval_route',
    'ltl_order_accessorial_provider_evidence_route',
    'ltl_order_accessorial_customer_visible_route',
    'ltl_order_accessorial_billing_handoff_route',
    'ltl_order_third_party_billing_account_approval_route',
    'ltl_order_third_party_billing_terms_override_route',
    'ltl_order_customer_billing_tax_surcharge_route',
    'ltl_order_customer_billing_currency_route',
    'ltl_order_customer_billing_contact_route',
    'ltl_batch15a_route_coverage',
    'ltl_batch15a_stable_errors',
    'ltl_batch15a_redacted_fields',
    'ltl_batch15a_accessorial_and_customer_billing_routes_cover_lifecycle_validation_and_redaction'
)

Assert-FileContains -Path $apiRoutes -Terms @(
    'LTL Batch 15A accessorial evidence and billing lifecycle APIs are implemented',
    'GET /api/ltl/orders/:order_id/accessorials',
    'POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/provider-evidence',
    'GET /api/ltl/orders/:order_id/accessorials/:accessorial_id/customer-visible',
    'LTL Batch 15A third-party billing and customer billing controls APIs are implemented',
    'PUT /api/ltl/orders/:order_id/third-party-billing',
    'POST /api/ltl/orders/:order_id/third-party-billing/account-approval',
    'PUT /api/ltl/orders/:order_id/customer-billing-rules/contact',
    'ltl_customer_billing_controls',
    'ltl_billing_customer_authorization_required',
    'billing-readiness',
    'billing-handoff'
)

Assert-FileContains -Path $classification -Terms @(
    'backend/migrations/0397_ltl_batch15a_billing_controls.sql',
    'required before LTL Batch 15A billing controls deploy'
)

Assert-FileContains -Path $manifest -Terms @(
    'backend/migrations/0397_ltl_batch15a_billing_controls.sql',
    'ad845d80ef1d707ab469c46ee8dd4e4c0586cb169cf5797ba8e7d2f814092cd6'
)

Assert-FileContains -Path $packageJson -Terms @(
    '"test:ltl:batch15a": "powershell -ExecutionPolicy Bypass -File scripts/ltl-batch15a-billing-controls-check.ps1"'
)

Assert-FileDoesNotContain -Path $tasks -Terms @(
    'Batch 15A - LTL accessorial evidence and customer billing controls',
    '412. [ ] Add LTL accessorial evidence and billing lifecycle.',
    '413. [ ] Add LTL third-party billing and customer billing controls.'
)

Write-Host 'LTL Batch 15A billing controls checks passed.'
