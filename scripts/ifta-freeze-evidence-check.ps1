$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root "docs\ifta-scope-freeze.md"
$apiRoutesPath = Join-Path $root "apiroutes.md"
$backendPath = Join-Path $root "backend\src\api\finance_ifta.rs"
$domainPath = Join-Path $root "backend\src\domain\ifta.rs"
$frontendPath = Join-Path $root "frontend\src\pages\ifta.rs"

$doc = Get-Content $docPath -Raw
$apiRoutes = Get-Content $apiRoutesPath -Raw
$backend = Get-Content $backendPath -Raw
$domain = Get-Content $domainPath -Raw
$frontend = Get-Content $frontendPath -Raw

$required = @(
    "# IFTA Scope Freeze Evidence",
    "Route Inventory",
    "API Contract Matrix",
    "Permission Matrix",
    "Redaction Matrix",
    "Audit Evidence Matrix",
    "Negative Test Matrix",
    "Export Matrix",
    "Recovery And Runbook Notes",
    "Owner Signoff",
    "ifta_observability_signals",
    "ifta_release_smoke_matrix",
    "ifta_freeze_evidence_matrix",
    "docs/ifta-scope-freeze.md",
    "GET /api/finance/ifta",
    "GET /api/finance/ifta/periods/:period_id/export",
    "desktop",
    "laptop_tablet",
    "narrow_width",
    "owner_signoff_required"
    "Final Freeze Evidence And Signoff Status"
    "final_freeze_status"
    "owner_signoff_status"
    "database_readiness_status"
    "compile_runtime_status"
    "route_inventory_status"
    "browser_evidence_status"
    "api_contract_status"
    "observability_status"
    "negative_path_status"
    "export_status"
    "remaining_release_blockers"
    "IFTA Cleanup Batch 6 final freeze evidence route impact"
)

$missing = @()
foreach ($needle in $required) {
    if (($doc -notlike "*$needle*") -and ($apiRoutes -notlike "*$needle*") -and ($backend -notlike "*$needle*") -and ($domain -notlike "*$needle*") -and ($frontend -notlike "*$needle*")) {
        $missing += $needle
    }
}

if ($missing.Count -gt 0) {
    throw "Missing IFTA freeze evidence contract: $($missing -join ', ')"
}

"IFTA freeze evidence contract passed."
