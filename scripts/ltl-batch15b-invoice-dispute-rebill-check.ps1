$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot

function Read-RepoFile {
    param([string]$Path)
    Get-Content -Raw -Path (Join-Path $root $Path)
}

function Assert-Contains {
    param(
        [string]$Content,
        [string]$Needle,
        [string]$Label
    )
    if (-not $Content.Contains($Needle)) {
        throw "Missing $Label`: $Needle"
    }
}

function Assert-NotContains {
    param(
        [string]$Content,
        [string]$Needle,
        [string]$Label
    )
    if ($Content.Contains($Needle)) {
        throw "Unexpected $Label`: $Needle"
    }
}

$backend = Read-RepoFile "backend/src/api/ltl_orders.rs"
$frontend = Read-RepoFile "frontend/src/pages/ltl_orders.rs"
$routes = Read-RepoFile "apiroutes.md"
$tasks = Read-RepoFile "enterpriseproduction.md"
$migration = Read-RepoFile "backend/migrations/0399_ltl_batch15b_invoice_dispute_rebill.sql"
$rollback = Read-RepoFile "docs/migration-rollback-classification.md"
$manifest = Read-RepoFile "docs/migration-manifest.sha256"
$package = Read-RepoFile "package.json"

foreach ($route in @(
    '"/orders/:order_id/carrier-invoice-audit"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/match"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/variance-review"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/approve"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/reject"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/dispute"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/documents"',
    '"/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/export"',
    '"/orders/:order_id/overcharge-disputes"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/submit"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/carrier-response"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/accept"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/deny"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/escalate"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/close"',
    '"/orders/:order_id/overcharge-disputes/:dispute_id/documents"',
    '"/orders/:order_id/customer-rebills"',
    '"/orders/:order_id/customer-rebills/:rebill_id/approval"',
    '"/orders/:order_id/customer-rebills/:rebill_id/approve"',
    '"/orders/:order_id/customer-rebills/:rebill_id/reject"',
    '"/orders/:order_id/customer-rebills/:rebill_id/credit"',
    '"/orders/:order_id/customer-rebills/:rebill_id/customer-dispute"',
    '"/orders/:order_id/customer-rebills/:rebill_id/invoice-adjustment"',
    '"/orders/:order_id/customer-rebills/:rebill_id/export"'
)) {
    Assert-Contains $backend $route "mounted backend route"
}

foreach ($needle in @(
    "struct LtlCarrierInvoiceAuditRequest",
    "struct LtlOverchargeDisputeRequest",
    "struct LtlCustomerRebillRequest",
    "record_ltl_carrier_invoice_audit_transaction",
    "record_ltl_overcharge_dispute_transaction",
    "record_ltl_customer_rebill_transaction",
    "ltl_carrier_invoice_handoff_blockers_from_rows",
    "ltl_overcharge_handoff_blockers_from_rows",
    "ltl_customer_rebill_handoff_blockers_from_rows",
    "fetch_ltl_carrier_invoice_audit_controls_for_update",
    "fetch_ltl_overcharge_dispute_controls_for_update",
    "fetch_ltl_customer_rebill_controls_for_update",
    "ltl_carrier_invoice_manager_approval_required",
    "ltl_overcharge_dispute_deadline_missed",
    "ltl_customer_rebill_redaction_required"
)) {
    Assert-Contains $backend $needle "backend Batch 15B control"
}

foreach ($needle in @(
    "create table if not exists ltl_carrier_invoice_audit_controls",
    "create table if not exists ltl_overcharge_dispute_controls",
    "create table if not exists ltl_customer_rebill_controls",
    "ltl_carrier_invoice_audit_invoice_uidx",
    "ltl_overcharge_dispute_duplicate_uidx",
    "ltl_customer_rebill_duplicate_uidx",
    "Rollback: export tenant-scoped carrier invoice audit rows"
)) {
    Assert-Contains $migration $needle "Batch 15B migration"
}

foreach ($needle in @(
    "ltl_order_carrier_invoice_audit_match_route",
    "ltl_order_carrier_invoice_audit_variance_review_route",
    "ltl_order_carrier_invoice_audit_approve_route",
    "ltl_order_carrier_invoice_audit_reject_route",
    "ltl_order_carrier_invoice_audit_dispute_route",
    "ltl_order_carrier_invoice_audit_documents_route",
    "ltl_order_carrier_invoice_audit_export_route",
    "ltl_order_overcharge_dispute_submit_route",
    "ltl_order_overcharge_dispute_carrier_response_route",
    "ltl_order_overcharge_dispute_accept_route",
    "ltl_order_overcharge_dispute_deny_route",
    "ltl_order_overcharge_dispute_escalate_route",
    "ltl_order_overcharge_dispute_close_route",
    "ltl_order_overcharge_dispute_documents_route",
    "ltl_order_customer_rebill_approve_route",
    "ltl_order_customer_rebill_reject_route",
    "ltl_order_customer_rebill_credit_route",
    "ltl_order_customer_rebill_customer_dispute_route",
    "ltl_order_customer_rebill_invoice_adjustment_route",
    "ltl_order_customer_rebill_export_route"
)) {
    Assert-Contains $frontend $needle "frontend Batch 15B route helper"
}

foreach ($needle in @(
    "LTL carrier invoice audit APIs are implemented",
    "LTL overcharge dispute APIs are implemented",
    "LTL customer rebill and credit APIs are implemented",
    "Task 414 LTL carrier invoice audit APIs completion",
    "Task 415 LTL overcharge dispute workflow completion",
    "Task 416 LTL customer rebill and credit workflow completion",
    "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/variance-review",
    "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/carrier-response",
    "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/invoice-adjustment",
    "ltl_carrier_invoice_manager_approval_required",
    "ltl_overcharge_dispute_deadline_missed",
    "ltl_customer_rebill_notification_visibility_required"
)) {
    Assert-Contains $routes $needle "apiroutes Batch 15B documentation"
}

Assert-NotContains $routes "LTL carrier invoice audit is prepared" "planned carrier invoice docs"
Assert-NotContains $routes "LTL overcharge disputes are prepared" "planned overcharge docs"
Assert-NotContains $routes "LTL customer rebill workflow is prepared" "planned rebill docs"
Assert-NotContains $tasks "Batch 15B" "completed Batch 15B task batch"
Assert-NotContains $tasks "414. [ ]" "completed Task 414"
Assert-NotContains $tasks "415. [ ]" "completed Task 415"
Assert-NotContains $tasks "416. [ ]" "completed Task 416"

Assert-Contains $rollback "0399_ltl_batch15b_invoice_dispute_rebill.sql" "rollback classification"
Assert-Contains $manifest "backend/migrations/0399_ltl_batch15b_invoice_dispute_rebill.sql" "migration manifest"
Assert-Contains $manifest "7f34f2f27b4fd2b238c7023d89949617a18fc49ba62356d97f60630f4e5ab59e" "migration checksum"
Assert-Contains $package '"test:ltl:batch15b": "powershell -ExecutionPolicy Bypass -File scripts/ltl-batch15b-invoice-dispute-rebill-check.ps1"' "package script"

Write-Host "LTL Batch 15B carrier invoice, overcharge dispute, and customer rebill focused checks passed."
