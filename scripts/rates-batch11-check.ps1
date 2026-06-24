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
    "commercial_financial_control_context",
    "finance_rate_commercial_financial_control_context",
    "contract vs spot vs tariff vs quote-promoted classification",
    "customer_carrier_hierarchy",
    "margin_floor_policy_outcomes",
    "approval_threshold_blockers",
    "low margin",
    "high cost",
    "expired-rate use",
    "manual override",
    "backdated rates",
    "future-dated rates",
    "margin_floors_enforced",
    "negative_margin_block",
    "cost_only_block",
    "sell_only_block",
    "manual_override_approval",
    "currency_tax_fee_policy",
    "finance_closeout_lock",
    "finance_permission_required",
    "approval_permission_required",
    "csrf_idempotency_required",
    "audit_required",
    "server_side_redaction"
)

Assert-FileContains -Path "frontend/src/page_frame.rs" -Needles @(
    "Commercial and financial controls",
    "Contract vs spot vs tariff vs quote-promoted classification",
    "Customer/carrier hierarchy",
    "Margin-floor policy outcomes",
    "Low margin blocker",
    "High cost blocker",
    "Expired-rate use blocker",
    "Manual override approval",
    "Backdated rates blocker",
    "Future-dated rates blocker",
    "Negative margin block",
    "Cost-only block",
    "Sell-only block",
    "Currency/tax/fee policy",
    "Finance closeout lock",
    "Finance permission required",
    "Approval permission required",
    "CSRF/idempotency required",
    "Audit required",
    "Server-side redaction"
)

Assert-FileContains -Path "apiroutes.md" -Needles @(
    "Rates Batch 11 commercial and financial controls contract",
    "GET /api/finance/rates",
    "GET /api/finance/rates/:rate_id",
    "commercial_financial_control_context",
    "contract vs spot vs tariff vs quote-promoted classification",
    "customer/carrier hierarchy",
    "margin-floor policy outcomes",
    "approval threshold blockers",
    "low margin",
    "high cost",
    "expired-rate use",
    "manual override",
    "backdated rates",
    "future-dated rates",
    "negative margin block",
    "cost-only block",
    "sell-only block",
    "finance closeout lock",
    "server-side redaction",
    "no new HTTP route"
)

Write-Host "Rates Batch 11 targeted static checks passed."
