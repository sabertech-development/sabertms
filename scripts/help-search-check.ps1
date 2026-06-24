$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $HelpApiPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-search-results",
    "help-saved-searches",
    "help-search-result-group",
    "Articles",
    "Requests",
    "Known Issues",
    "Status",
    "Related Workflows",
    "aria-live=`"polite`"",
    "Search results summary",
    "/api/help/search",
    "No matching Help results"
)

$BackendTerms = @(
    '.route("/search", get(search_help))',
    "GET /api/help/search",
    "HelpSearchQuery",
    "HelpSearchResponse",
    "HelpSearchResult",
    "result_type",
    "route_target",
    "safe_metadata",
    "query",
    "scope",
    "module",
    "status",
    "date_range",
    "limit",
    "rate_limit_state",
    "tenant_scope_enforced",
    "internal_notes_redacted",
    "private_diagnostics_redacted",
    "raw_payloads_redacted",
    "credentials_redacted"
)

$RouteTerms = @(
    "HELP-004",
    "Enterprise Help Search",
    "GET /api/help/search",
    "help_004_status: search_implemented",
    "grouped Help search",
    "permission-safe results"
)

$Missing = New-Object System.Collections.Generic.List[string]
function Require-Terms {
    param([string]$Name, [string]$Content, [string[]]$Terms)
    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing.Add("${Name}: $Term")
        }
    }
}

Require-Terms -Name "frontend help page" -Content $HelpPage -Terms $FrontendTerms
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-004 - Enterprise Help Search", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-004 was not removed after completion")
}

foreach ($Forbidden in @("raw provider payload", "private diagnostic detail", "credential value", "debug route")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden search/raw term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help search contract passed; task=HELP-004; route=GET /api/help/search"
