$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    "rate-new-rate-workflow",
    "show_rate_new_rate_workflow",
    "rate_draft_rows",
    "Add another rate",
    "Save all drafts",
    "Submit all for approval",
    "partial-success review",
    "RateValidationResponse",
    "format!(`"{route}/validate`")",
    "Request::post(validate_route.as_str())",
    "invalid_row_kept_visible"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing new-rate workflow marker $Marker"
    }
}

foreach ($Stage in @(
    "Parties",
    "Lane",
    "Equipment",
    "Pricing",
    "Accessorials/Fuel",
    "Effective Window",
    "Approval/Evidence",
    "Documents",
    "Review & Save"
)) {
    if ($PageFrame -notmatch [regex]::Escape("`"$Stage`"")) {
        $Missing += "frontend/src/page_frame.rs: missing workflow stage $Stage"
    }
}

foreach ($Marker in @(
    'route("/validate", post(validate_finance_rate))',
    "async fn validate_finance_rate",
    "finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, true)",
    "POST /api/finance/rates/validate",
    "POST /api/finance/rates",
    "PATCH /api/finance/rates/:rate_id",
    "finance_rate_validate",
    "finance_rate_overlap",
    "finance_rate_stale_version",
    "idempotency_key(&headers)",
    '"invalid_row_kept_visible": true',
    '"persisted": false'
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing validate/create/update marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 7 new rate workflow route impact",
    "POST /api/finance/rates",
    "PATCH /api/finance/rates/:rate_id",
    "POST /api/finance/rates/validate",
    "finance.rates.write",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "expected_version",
    "invalid_row_kept_visible",
    "partial-success review"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 7 route marker $Marker"
    }
}

if ($Backlog -match "### Task 7 - Implement New Rate Workflow") {
    $Missing += "rates.md: Task 7 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 7 new rate workflow contract passed."
