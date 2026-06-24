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

Assert-FileContains -Path "frontend/src/pages/tms_shell.rs" -Needles @(
    "NEW_LOAD_RATE_LOOKUP_ROUTE",
    "starter-new-load-rate-selector",
    "starter_selected_rate_snapshot",
    "starter_apply_selected_rate_snapshot",
    "selected_rate_snapshot",
    "Use selected rate",
    "No matching rate",
    "Request/enter spot rate",
    "Quote builder rate selector",
    "starter_quote_rate_lookup_route",
    "starter_quote_selected_rate_snapshot",
    "quote_rate_selection_context",
    "no_match",
    "multi_match",
    "expired_match",
    "stale_version",
    "permission_redacted"
)

Assert-FileContains -Path "backend/src/api/finance_rates.rs" -Needles @(
    "load_quote_rate_selection_context",
    "finance_rate_load_quote_selection_context",
    "rate_lookup_selection_contract",
    "selected_rate_version_preserved",
    "rate_selection_explainability_context",
    "selected",
    "skipped",
    "no_match",
    "multi_match",
    "expired_match",
    "permission_redacted",
    "prevents_fake_usage_or_unintended_load_invoice_carrier_pay_creation"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 5 load and quote selection contract",
    "GET /api/finance/rates?effective_status=active&approval_state=approved",
    "POST /api/loadboard/loads",
    "selected_rate_snapshot",
    "Quote builder rate selector",
    "selected_rate_version_preserved",
    "rate_selection_explainability_context",
    "no-match",
    "multi-match",
    "expired-match",
    "stale-version",
    "permission-redacted",
    "no fake usage"
)

Write-Host "Rates Batch 5 targeted static checks passed."
