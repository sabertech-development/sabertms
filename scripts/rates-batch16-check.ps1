$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (-not (Test-Path $Path)) {
        throw "Missing expected file: $Path"
    }

    $content = Get-Content -Raw -Path $Path
    foreach ($needle in $Needles) {
        if ($content -notlike "*$needle*") {
            throw "Expected '$Path' to contain '$needle'"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "accessibility_viewport_freeze_evidence_context",
    "finance_rate_accessibility_viewport_freeze_evidence_context",
    "desktop layout",
    "laptop layout",
    "narrow layout",
    "mobile-adjacent layout",
    "no overlapping text",
    "no raw concatenated labels",
    "no page-wide horizontal scroll outside the table",
    "stable focus order",
    "accessible names",
    "visible focus states",
    "keyboard operation",
    "responsive inspector sheet",
    "empty",
    "loading",
    "no-results",
    "denied",
    "degraded",
    "failed",
    "stale-version",
    "conflict",
    "approval-blocked",
    "import-failed",
    "export-empty",
    "support-denied",
    "permission_denial_tests_cover_every_route",
    "redaction_tests_cover_every_route",
    "route_doc_tests_cover_every_route",
    "audit_tests_cover_every_route",
    "csrf_tests_cover_every_mutation_route",
    "idempotency_tests_cover_every_mutation_route",
    "tenant_boundary_tests_cover_every_route"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Accessibility, viewports, and freeze evidence",
    "Desktop layout",
    "Laptop layout",
    "Narrow layout",
    "Mobile-adjacent layout",
    "No overlapping text",
    "No raw concatenated labels",
    "No page-wide horizontal scroll outside the table",
    "Stable focus order",
    "Accessible names",
    "Visible focus states",
    "Keyboard operation",
    "Responsive inspector sheet",
    "Empty state",
    "Loading state",
    "No-results state",
    "Denied state",
    "Degraded state",
    "Failed state",
    "Stale-version state",
    "Conflict state",
    "Approval-blocked state",
    "Import-failed state",
    "Export-empty state",
    "Support-denied state"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 16 accessibility, viewports, and freeze evidence contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "accessibility_viewport_freeze_evidence_context",
    "desktop, laptop, narrow, and mobile-adjacent layouts",
    "no overlapping text",
    "no raw concatenated labels",
    "no page-wide horizontal scroll outside the table",
    "stable focus order",
    "accessible names",
    "visible focus states",
    "keyboard operation",
    "responsive inspector sheet",
    "empty, loading, no-results, denied, degraded, failed, stale-version, conflict, approval-blocked, import-failed, export-empty, and support-denied",
    "permission denial",
    "redaction",
    "route-doc",
    "audit",
    "CSRF",
    "idempotency",
    "tenant-boundary",
    "no new HTTP route"
)

Write-Host "Rates Batch 16 targeted static checks passed."
