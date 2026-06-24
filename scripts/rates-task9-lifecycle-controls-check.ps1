$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Action in @("expire", "reactivate", "archive", "restore", "supersede", "renew", "duplicate", "suspend", "dispute")) {
    $Route = "route(`"/:rate_id/$Action`", post(${Action}_finance_rate))"
    if ($Backend -notmatch [regex]::Escape($Route)) {
        $Missing += "backend/src/api/finance_rates.rs: missing lifecycle route $Action"
    }
    if ($Routes -notmatch [regex]::Escape("POST /api/finance/rates/:rate_id/$Action")) {
        $Missing += "apiroutes.md: missing lifecycle route doc $Action"
    }
}

foreach ($Marker in @(
    "finance_rate_lifecycle_action",
    "FINANCE_RATES_WRITE",
    "finance_rates_mutation_user(state, headers, FINANCE_RATES_WRITE, true)",
    "expected_version",
    "idempotency_key(headers)",
    "finance_rate_reason_required",
    "finance_rate_legal_hold_blocked",
    "finance_rate_closed_period_blocked",
    "hard_delete_blocked",
    "historical_snapshot_preserved",
    "version_history_preserved",
    "replacement_relationship",
    "insert_rate_version",
    "audit_finance_rate"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing lifecycle marker $Marker"
    }
}

foreach ($Marker in @(
    "Expire",
    "Reactivate",
    "Archive",
    "Duplicate as draft",
    "Wrong-rate dispute flow",
    "Contract renewal workflow",
    "Closed or disputed rollback blocked",
    "Destructive archive blocked",
    "Legal hold blocks purge"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing lifecycle UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 9 lifecycle controls route impact",
    "finance.rates.write",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "expected_version",
    "finance_rate_closed_period_blocked",
    "finance_rate_legal_hold_blocked",
    "historical_snapshot_preserved",
    "version_history_preserved",
    "hard_delete_blocked"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 9 marker $Marker"
    }
}

if ($Backlog -match "### Task 9 - Implement Rate Lifecycle Controls") {
    $Missing += "rates.md: Task 9 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 9 lifecycle controls contract passed."
