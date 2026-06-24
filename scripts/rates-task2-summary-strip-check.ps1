$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$BackendPath = Join-Path $Root 'backend/src/api/finance_rates.rs'
$FramePath = Join-Path $Root 'frontend/src/page_frame.rs'
$StylesPath = Join-Path $Root 'frontend/styles.css'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PlanPath = Join-Path $Root 'rates.md'

foreach ($Path in @($BackendPath, $FramePath, $StylesPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Rates Task 2 input: $Path"
    }
}

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frame = Get-Content -Raw -LiteralPath $FramePath
$Styles = Get-Content -Raw -LiteralPath $StylesPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Plan = Get-Content -Raw -LiteralPath $PlanPath

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

$SummaryTerms = @(
    'active_count',
    'pending_approval_count',
    'expiring_soon_count',
    'expired_count',
    'draft_count',
    'import_review_count',
    'conflict_count',
    'missing_evidence_count',
    'active_load_usage_count',
    'legal_hold_count',
    'redaction_state',
    'margin_summary'
)

Require-Terms -Name 'backend/src/api/finance_rates.rs' -Content $Backend -Terms ($SummaryTerms + @(
    '.route("/summary", get(get_finance_rates_summary))',
    'FinanceRateSummaryRow',
    'get_finance_rates_summary',
    'finance_rate_summary_payload',
    'finance_rate_summary_from_records',
    'finance_rate_summary',
    'GET /api/finance/rates/summary',
    'finance_rate_summary_query_failed',
    'FINANCE_RATES_READ',
    'FINANCE_RATES_MARGIN'
))

Require-Terms -Name 'frontend/src/page_frame.rs' -Content $Frame -Terms ($SummaryTerms + @(
    'FinanceRateSummary',
    'rate_summary',
    'payload.summary',
    'rates-summary-strip',
    'route-backed-rates-summary',
    'rate_summary_items',
    'Used On Active Loads',
    'Legal Hold'
))

Require-Terms -Name 'frontend/styles.css' -Content $Styles -Terms @(
    '.rates-summary-strip',
    '.rates-summary-item',
    'grid-template-columns: repeat(auto-fit, minmax(116px, 1fr))',
    'overflow-wrap: anywhere'
)

Require-Terms -Name 'apiroutes.md' -Content $Routes -Terms ($SummaryTerms + @(
    'Rates Task 2 summary strip route impact',
    'GET /api/finance/rates/summary',
    'finance.rates.margin',
    'finance_rate_summary_query_failed',
    'adds API route `GET /api/finance/rates/summary`'
))

if ($Plan.Contains('### Task 2 - Implement Rates Summary Strip')) {
    $Missing += 'rates.md: Task 2 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Rates Task 2 summary strip contract passed.'
