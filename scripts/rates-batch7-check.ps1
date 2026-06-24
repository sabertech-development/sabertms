$ErrorActionPreference = "Stop"

function Assert-FileContains {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Needles
    )

    if (!(Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($needle in $Needles) {
        if (!$content.Contains($needle)) {
            throw "Missing '$needle' in $Path"
        }
    }
}

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "conflict_detection_context",
    "finance_rate_conflict_detection_context",
    "finance_rate_conflict_warning_context",
    "rating_explanation_context",
    "finance_rate_rating_explanation_context",
    "test_rate_simulator_context",
    "finance_rate_safe_preview_simulator_context",
    "quote_promotion_context",
    "finance_rate_quote_promotion_context",
    "customer",
    "carrier",
    "origin",
    "destination",
    "lane_direction",
    "mode",
    "equipment",
    "effective_date",
    "rate_basis",
    "source",
    "preview_only",
    "route_backed_preview_only",
    "no_fake_usage",
    "no_load_invoice_carrier_pay_creation"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Operator-safe conflict warnings",
    "duplicate and overlap warnings",
    "before create, update, approve, and import apply",
    "Test Rate",
    "preview-only",
    "rating explanation",
    "quote-to-rate promotion",
    "promotion state",
    "approval state",
    "usage limits",
    "no fake usage",
    "no load/invoice/carrier-pay creation",
    "conflict_warning_summary",
    "rating_explanation_summary",
    "test_rate_simulator_summary",
    "quote_promotion_summary"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 7 conflict detection, Test Rate preview, and quote promotion contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "conflict_detection_context",
    "rating_explanation_context",
    "test_rate_simulator_context",
    "quote_promotion_context",
    "duplicate and overlap warnings",
    "before create, update, approve, and import apply",
    "preview-only",
    "no fake usage",
    "no load/invoice/carrier-pay creation",
    "quote-to-rate promotion",
    "no new HTTP route"
)

Write-Host "Rates Batch 7 targeted static checks passed."
