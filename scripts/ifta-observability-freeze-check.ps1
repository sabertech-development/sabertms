$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root "docs\ifta-scope-freeze.md"
$apiRoutesPath = Join-Path $root "apiroutes.md"
$backendPath = Join-Path $root "backend\src\api\finance_ifta.rs"
$iftaPlanPath = Join-Path $root "ifta.md"

$doc = Get-Content $docPath -Raw
$apiRoutes = Get-Content $apiRoutesPath -Raw
$backend = Get-Content $backendPath -Raw
$iftaPlan = Get-Content $iftaPlanPath -Raw

$requiredSignals = @(
    "ifta_list_health",
    "ifta_detail_health",
    "ifta_slow_query_ms",
    "ifta_failed_exports_total",
    "ifta_recalculation_failures_total",
    "ifta_closeout_denials_total",
    "ifta_evidence_source_failures_total",
    "ifta_permission_denials_total",
    "ifta_redaction_decisions_total",
    "ifta_stale_version_conflicts_total",
    "ifta_idempotency_conflicts_total",
    "ifta_audit_write_failures_total"
)

$requiredBackend = @(
    "fn ifta_observability_signals()",
    "support_safe",
    "route_family",
    "/api/finance/ifta",
    "runbook_document",
    "docs/ifta-scope-freeze.md",
    "GET /api/finance/ifta/periods/:period_id/support"
) + $requiredSignals

$requiredDocs = @(
    "## Observability Freeze Decision",
    "decision: contract metadata is sufficient for IFTA production freeze",
    "no new browser route",
    "no new backend HTTP API route",
    "support-safe metadata",
    "finance.ifta.support",
    "stable redacted errors",
    "no raw SQL",
    "no provider payload",
    "no stack trace",
    "live counters or dashboards remain a future platform observability task"
) + $requiredSignals

$requiredRoutes = @(
    "IFTA Cleanup Batch 5 live observability route impact",
    "no browser route or backend HTTP API route was added or changed",
    "GET /api/finance/ifta/periods/:period_id/support",
    "support-safe observability metadata",
    "live counters or dashboards remain a future platform observability task"
) + $requiredSignals

$missing = @()
foreach ($needle in $requiredBackend) {
    if ($backend -notlike "*$needle*") {
        $missing += "backend:$needle"
    }
}
foreach ($needle in $requiredDocs) {
    if ($doc -notlike "*$needle*") {
        $missing += "docs:$needle"
    }
}
foreach ($needle in $requiredRoutes) {
    if ($apiRoutes -notlike "*$needle*") {
        $missing += "apiroutes:$needle"
    }
}

if ($iftaPlan -like "*### IFTA Cleanup Batch 5*") {
    $missing += "ifta.md:completed Batch 5 still present"
}
if ($iftaPlan -like "*### IFTA Cleanup Batch*") {
    $missing += "ifta.md:cleanup batch still present"
}
if ($iftaPlan -notlike "*No IFTA cleanup batches remain in this file*") {
    $missing += "ifta.md:no remaining batch marker missing"
}

if ($missing.Count -gt 0) {
    throw "Missing IFTA observability freeze contract: $($missing -join ', ')"
}

"IFTA observability freeze contract passed."
