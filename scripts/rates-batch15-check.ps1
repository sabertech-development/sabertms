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
    "production_hardening_performance_context",
    "finance_rate_production_hardening_performance_context",
    "pagination",
    "cursor behavior",
    "large rate-book usability",
    "safe degraded states",
    "permission denial states",
    "empty export state",
    "header-only export state",
    "no request storms",
    "bounded_limits_enforced",
    "cursor_pagination_contracts",
    "indexed_filters_required",
    "saved_view_query_safety",
    "export_size_limits",
    "import_size_limits",
    "slow_query_protection",
    "operator_safe_degraded_states",
    "rate_limits_required",
    "stable_errors_required",
    "permission_denial_shape",
    "server_side_redaction"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Production hardening and performance",
    "Pagination",
    "Cursor behavior",
    "Large rate-book usability",
    "Safe degraded states",
    "Permission denial states",
    "Empty export state",
    "Header-only export state",
    "No request storms",
    "Bounded limits",
    "Indexed filters",
    "Saved-view query safety",
    "Export size limits",
    "Import size limits",
    "Slow-query protection",
    "Operator-safe degraded states",
    "Rate limits",
    "Stable errors",
    "Permission denial shape",
    "Server-side redaction"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 15 production hardening and performance contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "production_hardening_performance_context",
    "pagination",
    "cursor behavior",
    "large rate-book usability",
    "safe degraded states",
    "permission denial states",
    "empty export state",
    "header-only export state",
    "no request storms",
    "bounded limits",
    "cursor/pagination contracts",
    "indexed filters",
    "saved-view query safety",
    "export size limits",
    "import size limits",
    "slow-query protection",
    "rate limits",
    "stable errors",
    "permission denial shape",
    "server-side redaction",
    "no new HTTP route"
)

Write-Host "Rates Batch 15 targeted static checks passed."
