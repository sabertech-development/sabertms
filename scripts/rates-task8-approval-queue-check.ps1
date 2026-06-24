$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    'route("/approvals", get(list_finance_rate_approvals))',
    'route("/:rate_id/submit", post(submit_finance_rate))',
    'route("/:rate_id/approve", post(approve_finance_rate))',
    'route("/:rate_id/reject", post(reject_finance_rate))',
    'post(request_finance_rate_changes)',
    "async fn list_finance_rate_approvals",
    "async fn submit_finance_rate",
    "async fn approve_finance_rate",
    "async fn reject_finance_rate",
    "async fn request_finance_rate_changes",
    "finance_rate_approval_action",
    "FINANCE_RATES_APPROVE",
    "finance_rate_self_approval_blocked",
    "finance_rate_stale_version",
    "finance_rate_reason_required",
    "finance_rate_approval_threshold_policy_context",
    "finance_rate_segregation_of_duties_context",
    "finance_rate_approval_sla_context",
    "idempotency_key(headers)",
    "expected_version",
    "backup_owner",
    "delegation_reason",
    "threshold_policy"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing approval marker $Marker"
    }
}

foreach ($Policy in @(
    "low margin",
    "high carrier cost",
    "expired-rate use",
    "manual override",
    "backdated rate",
    "future-dated rate",
    "conflict override"
)) {
    if ($Backend -notmatch [regex]::Escape($Policy)) {
        $Missing += "backend/src/api/finance_rates.rs: missing threshold policy $Policy"
    }
}

foreach ($Marker in @(
    "Submit",
    "Approve",
    "Reject",
    "Request changes",
    "Refresh approvals",
    "Backup approver",
    "Stale approvals cannot activate",
    "Same operator cannot approve",
    "Operator-safe self-approval error"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing approval UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 8 approval queue and segregation route impact",
    "GET /api/finance/rates/approvals",
    "POST /api/finance/rates/:rate_id/submit",
    "POST /api/finance/rates/:rate_id/approve",
    "POST /api/finance/rates/:rate_id/reject",
    "POST /api/finance/rates/:rate_id/request-changes",
    "finance.rates.approve",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "finance_rate_self_approval_blocked",
    "finance_rate_stale_version"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 8 route marker $Marker"
    }
}

if ($Backlog -match "### Task 8 - Implement Approval Queue And Segregation Of Duties") {
    $Missing += "rates.md: Task 8 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 8 approval queue contract passed."
