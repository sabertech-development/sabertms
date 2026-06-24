$ErrorActionPreference = "Stop"

$Repo = Split-Path -Parent $PSScriptRoot
$ApiMod = Get-Content (Join-Path $Repo "backend/src/api/mod.rs") -Raw
$Backend = Get-Content (Join-Path $Repo "backend/src/api/finance_rates.rs") -Raw
$PageFrame = Get-Content (Join-Path $Repo "frontend/src/page_frame.rs") -Raw
$Routes = Get-Content (Join-Path $Repo "apiroutes.md") -Raw
$Backlog = Get-Content (Join-Path $Repo "rates.md") -Raw

$Missing = @()

foreach ($Marker in @(
    "finance_rate_book_routes",
    ".nest(`"/finance/rate-books`", finance_rate_book_routes())"
)) {
    if ($ApiMod -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/mod.rs: missing route mount marker $Marker"
    }
}

foreach ($Marker in @(
    "pub fn finance_rate_book_routes()",
    'route("/", get(list_finance_rate_books).post(create_finance_rate_book))',
    'get(get_finance_rate_book).patch(update_finance_rate_book)',
    'route("/:rate_book_id/submit", post(submit_finance_rate_book))',
    'route("/:rate_book_id/approve", post(approve_finance_rate_book))',
    "FinanceRateBookMutation",
    "async fn list_finance_rate_books",
    "async fn get_finance_rate_book",
    "async fn create_finance_rate_book",
    "async fn update_finance_rate_book",
    "async fn submit_finance_rate_book",
    "async fn approve_finance_rate_book",
    "finance_rate_book_mutation",
    "finance_rate_book_context",
    "finance_rate_tariff_governance_context",
    "tenant_scoped",
    "version_history_preserved",
    "evidence_required",
    "FINANCE_RATES_WRITE",
    "FINANCE_RATES_APPROVE",
    "FINANCE_RATES_MARGIN",
    "idempotency_key(headers)"
)) {
    if ($Backend -notmatch [regex]::Escape($Marker)) {
        $Missing += "backend/src/api/finance_rates.rs: missing rate-book marker $Marker"
    }
}

foreach ($Marker in @(
    "Customer rate books",
    "Carrier rate books",
    "Contract rate books",
    "Tariff rate books",
    "Spot/quote rate books",
    "Rate book detail",
    "Customer-specific rate book view",
    "Carrier-specific rate book view",
    "No ambiguous tariff acceptance"
)) {
    if ($PageFrame -notmatch [regex]::Escape($Marker)) {
        $Missing += "frontend/src/page_frame.rs: missing rate-book UI marker $Marker"
    }
}

foreach ($Marker in @(
    "Rates Task 13 rate books and tariff governance route impact",
    "GET /api/finance/rate-books",
    "GET /api/finance/rate-books/:rate_book_id",
    "POST /api/finance/rate-books",
    "PATCH /api/finance/rate-books/:rate_book_id",
    "POST /api/finance/rate-books/:rate_book_id/submit",
    "POST /api/finance/rate-books/:rate_book_id/approve",
    "finance.rates.write",
    "finance.rates.approve",
    "x-sabertms-csrf: finance.v1",
    "idempotency-key",
    "version history",
    "tariff_governance_context"
)) {
    if ($Routes -notmatch [regex]::Escape($Marker)) {
        $Missing += "apiroutes.md: missing Task 13 route marker $Marker"
    }
}

if ($Backlog -match "### Task 13 - Implement Rate Books And Tariff Governance") {
    $Missing += "rates.md: Task 13 was not removed after completion"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Rates Task 13 rate books contract passed."
