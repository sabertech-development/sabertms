$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$RatesPagePath = Join-Path $Root 'frontend/src/pages/rates.rs'
$FramePath = Join-Path $Root 'frontend/src/page_frame.rs'
$BackendPath = Join-Path $Root 'backend/src/api/finance_rates.rs'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PlanPath = Join-Path $Root 'rates.md'

foreach ($Path in @($RatesPagePath, $FramePath, $BackendPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Rates Task 3 input: $Path"
    }
}

$RatesPage = Get-Content -Raw -LiteralPath $RatesPagePath
$Frame = Get-Content -Raw -LiteralPath $FramePath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Plan = Get-Content -Raw -LiteralPath $PlanPath
$Missing = @()

function Require-Terms {
    param([string]$Name, [string]$Content, [string[]]$Terms)
    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

$Tabs = @('Active','Pending Approval','Expired','Drafts','Import Review','Conflicts','Expiring Soon','Usage','Legal Hold','Data Quality')
$Filters = @('customer','carrier','origin','destination','lane','mode','equipment','service_level','rate_type','source','import_batch','effective_status','approval_state','conflict_state','owner','rate_book','legal_hold_state','currency')
$Roles = @('pricing_analyst','operations','finance','sales_account_management','compliance_audit','support','customer_portal','carrier_portal','external_api_consumers')

Require-Terms -Name 'frontend/src/pages/rates.rs' -Content $RatesPage -Terms $Tabs
Require-Terms -Name 'frontend/src/page_frame.rs' -Content $Frame -Terms ($Filters + @(
    'RateFilterState',
    'FinanceRateSavedView',
    'FinanceRateSavedViewWriteRequest',
    'rate_filter_query',
    'apply_rate_saved_view',
    'Request::post',
    'Origin',
    'Destination',
    'Rate type',
    'Import batch',
    'Conflict state',
    'Owner',
    'Rate book',
    'Legal hold state'
))
Require-Terms -Name 'backend/src/api/finance_rates.rs' -Content $Backend -Terms ($Filters + $Roles + @(
    '.route("/role-views", get(get_finance_rate_role_views))',
    'get_finance_rate_role_views',
    'finance_rate_role_views_context',
    'POST /api/finance/rates/saved-views',
    'PATCH /api/finance/rates/saved-views/:view_id',
    'patch_finance_rate_saved_view',
    'finance_rate_saved_view_redacted_filters',
    'is_restricted_saved_view_metadata_key',
    'x-sabertms-csrf',
    'idempotency-key'
))
Require-Terms -Name 'apiroutes.md' -Content $Routes -Terms ($Tabs + $Filters + $Roles + @(
    'Rates Task 3 tabs filters saved views and role views route impact',
    'GET /api/finance/rates/role-views',
    'POST /api/finance/rates/saved-views',
    'PATCH /api/finance/rates/saved-views/:view_id',
    'redacted saved-view metadata'
))

if ($Plan.Contains('### Task 3 - Implement Tabs, Filters, Saved Views, And Role Views')) {
    $Missing += 'rates.md: Task 3 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Rates Task 3 tabs/filter/saved-view/role-view contract passed.'
