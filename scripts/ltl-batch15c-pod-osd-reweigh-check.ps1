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
$migration = Read-RepoFile "backend/migrations/0398_ltl_batch15c_pod_osd_reweigh.sql"
$rollback = Read-RepoFile "docs/migration-rollback-classification.md"
$manifest = Read-RepoFile "docs/migration-manifest.sha256"

foreach ($route in @(
    '"/orders/:order_id/delivery-receipts"',
    '"/orders/:order_id/pod/upload"',
    '"/orders/:order_id/pod/provider-ingestion"',
    '"/orders/:order_id/delivery-receipts/:receipt_id/review"',
    '"/orders/:order_id/osd-details"',
    '"/orders/:order_id/osd-details/:osd_id/claim-link"',
    '"/orders/:order_id/osd-details/:osd_id/shortage"',
    '"/orders/:order_id/osd-details/:osd_id/overage"',
    '"/orders/:order_id/osd-details/:osd_id/damage"',
    '"/orders/:order_id/osd-details/:osd_id/refusal"',
    '"/orders/:order_id/osd-details/:osd_id/concealed-damage"',
    '"/orders/:order_id/reweigh-reclass"',
    '"/orders/:order_id/reweigh-reclass/packets"',
    '"/orders/:order_id/reweigh-reclass/packets/:packet_id/export"',
    '"/orders/:order_id/reweigh-reclass/:change_id/decision"',
    '"/orders/:order_id/reweigh-reclass/:change_id/dispute"',
    '"/orders/:order_id/reweigh-reclass/:change_id/carrier-evidence"',
    '"/orders/:order_id/reweigh-reclass/:change_id/customer-approval"',
    '"/orders/:order_id/reweigh-reclass/:change_id/billing-impact"',
    '"/orders/:order_id/reweigh-reclass/:change_id/document-packet"',
    '"/orders/:order_id/reweigh-reclass/:change_id/export"'
)) {
    Assert-Contains $backend $route "mounted backend route"
}

foreach ($needle in @(
    "struct LtlPodOsdControlRequest",
    "struct LtlReweighReclassControlRequest",
    "ltl_pod_osd_handoff_blockers_from_rows",
    "ltl_reweigh_reclass_handoff_blockers_from_rows",
    "fetch_ltl_pod_osd_controls_for_update",
    "fetch_ltl_reweigh_reclass_controls_for_update",
    "apply_ltl_pod_osd_side_effect",
    "apply_ltl_reweigh_reclass_side_effect",
    "can_manage_ltl_reweigh_reclass",
    "ltl_pod_document_quarantined",
    "ltl_pod_contradictory",
    "ltl_osd_claim_link_required",
    "ltl_reweigh_reclass_accounting_sync_pending",
    "ltl_reweigh_reclass_customer_approval_required"
)) {
    Assert-Contains $backend $needle "backend Batch 15C control"
}

foreach ($needle in @(
    "create table if not exists ltl_pod_osd_controls",
    "create table if not exists ltl_reweigh_reclass_controls",
    "ltl_pod_osd_controls_duplicate_uidx",
    "ltl_reweigh_reclass_duplicate_uidx",
    "ltl_pod_osd_controls_review_state_check",
    "ltl_reweigh_reclass_accounting_sync_check"
)) {
    Assert-Contains $migration $needle "Batch 15C migration"
}

foreach ($needle in @(
    "ltl_order_pod_upload_route",
    "ltl_order_pod_provider_ingestion_route",
    "ltl_order_osd_shortage_route",
    "ltl_order_osd_overage_route",
    "ltl_order_osd_damage_route",
    "ltl_order_osd_refusal_route",
    "ltl_order_osd_concealed_damage_route",
    "ltl_order_reweigh_reclass_packet_route",
    "ltl_order_reweigh_reclass_packet_export_route",
    "ltl_order_reweigh_reclass_dispute_route",
    "ltl_order_reweigh_reclass_carrier_evidence_route",
    "ltl_order_reweigh_reclass_customer_approval_route",
    "ltl_order_reweigh_reclass_billing_impact_route",
    "ltl_order_reweigh_reclass_document_packet_route",
    "ltl_order_reweigh_reclass_export_route"
)) {
    Assert-Contains $frontend $needle "frontend Batch 15C helper/test"
}

foreach ($needle in @(
    "Task 417 LTL delivery receipt, POD, and OS&D accounting controls completion",
    "Task 418 LTL reweigh and reclass financial workflow completion",
    "GET/POST /api/ltl/orders/:order_id/delivery-receipts",
    "POST /api/ltl/orders/:order_id/pod/upload",
    "POST /api/ltl/orders/:order_id/pod/provider-ingestion",
    "POST /api/ltl/orders/:order_id/osd-details/:osd_id/concealed-damage",
    "GET/POST /api/ltl/orders/:order_id/reweigh-reclass",
    "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/billing-impact",
    "GET /api/ltl/orders/:order_id/reweigh-reclass/:change_id/export",
    "ltl_pod_osd_audit_failed",
    "ltl_reweigh_reclass_audit_failed"
)) {
    Assert-Contains $routes $needle "apiroutes Batch 15C documentation"
}

Assert-NotContains $routes "planned GET/POST /api/ltl/orders/:order_id/delivery-receipts" "planned delivery receipt route"
Assert-NotContains $routes "planned GET/POST /api/ltl/orders/:order_id/osd-details" "planned OS&D route"
Assert-NotContains $routes "planned POST /api/ltl/orders/:order_id/reweigh-reclass" "planned reweigh/reclass route"
Assert-NotContains $tasks "Batch 15C" "completed Batch 15C task batch"
Assert-NotContains $tasks "417. [ ]" "completed Task 417"
Assert-NotContains $tasks "418. [ ]" "completed Task 418"

Assert-Contains $rollback "0398_ltl_batch15c_pod_osd_reweigh.sql" "rollback classification"
Assert-Contains $manifest "backend/migrations/0398_ltl_batch15c_pod_osd_reweigh.sql" "migration manifest checksum"

Write-Host "LTL Batch 15C POD/OS&D and reweigh/reclass focused checks passed."
