$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    'route("/conflicts", post(check_finance_rate_conflicts))',
    'route("/:rate_id/conflicts", get(get_finance_rate_conflicts))',
    "async fn check_finance_rate_conflicts",
    "async fn get_finance_rate_conflicts",
    "POST /api/finance/rates/conflicts",
    "GET /api/finance/rates/:rate_id/conflicts",
    "rate_duplicate_or_overlap",
    "fail_closed",
    "approved_override_required",
    "comparison_dimensions",
    "winning_rate",
    "skipped_matching_rates",
    "precedence_reason",
    "conflict_severity",
    "match_confidence",
    "safe_resolution_path",
    "restricted_financial_values_redacted",
    "finance_rate_precedence_context",
    "finance_rate_conflict_warning_context",
    "finance_rate_duplicate_detection_context"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing conflict marker $Marker"
    }
}

foreach ($Dimension in @(
    "customer",
    "carrier",
    "origin",
    "destination",
    "lane_direction",
    "mode",
    "equipment",
    "service_level",
    "effective_dates",
    "rate_basis",
    "source",
    "rate_book",
    "approval_state",
    "currency",
    "accessorial_fuel_scope"
)) {
    if ($Backend -notmatch [regex]::Escape($Dimension)) {
        $Missing += "backend/src/api/finance_rates.rs: missing comparison dimension $Dimension"
    }
}

foreach ($Marker in @(
    "Rate precedence",
    "winning rate",
    "skipped matching rates",
    "Possible duplicate",
    "Exact duplicate",
    "Near duplicate",
    "Date overlap comparison"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing conflict UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 10 conflict duplicate and precedence route impact",
    "POST /api/finance/rates/conflicts",
    "GET /api/finance/rates/:rate_id/conflicts",
    "finance.rates.write",
    "idempotency",
    "fail-closed",
    "winning_rate",
    "skipped_matching_rates",
    "restricted_financial_values_redacted",
    "finance.rates.margin"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 10 marker $Marker"
    }
}

if ($Backlog -match "### Task 10 - Implement Conflict, Duplicate, And Precedence Engine") {
    $Missing += "rates.md: Task 10 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 10 conflict and precedence contract passed."
