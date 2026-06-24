$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$ApiModPath = Join-Path $Root "backend/src/api/mod.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $ApiModPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

if (-not (Test-Path -LiteralPath $HelpApiPath)) {
    Write-Error "missing backend/src/api/help.rs"
    exit 1
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$ApiMod = Get-Content -LiteralPath $ApiModPath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-command-desk",
    "help-command-header",
    "help-primary-search",
    "help-summary-strip",
    "help-surface-grid",
    "Learn",
    "Support Requests",
    "Known Issues",
    "Status",
    "Open requests",
    "Awaiting customer",
    "Known issues",
    "Degraded services",
    "Last updated",
    "Help overview unavailable",
    "data-api-route=HELP_OVERVIEW_API_ROUTE",
    "No raw copy",
    "Route backed",
    "Keyboard ready"
)

$BackendTerms = @(
    "pub fn help_routes() -> Router<AppState>",
    '.route("/overview", get(get_help_overview))',
    "GET /api/help/overview",
    "require_user",
    "company_scope",
    "HelpOverviewResponse",
    "open_requests",
    "awaiting_customer",
    "known_issues",
    "degraded_services",
    "recommended_articles",
    "last_refreshed",
    "data_state",
    "unconfigured",
    "available"
)

$RouteTerms = @(
    "HELP-002",
    "GET /api/help/overview",
    "/help",
    "Premium Help Home And Command Desk",
    "help_002_status: command_desk_implemented",
    "tenant-scoped summary counts"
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
Require-Terms -Name "api mod" -Content $ApiMod -Terms @("help::help_routes", "pub mod help", '.nest("/help", help_routes())')
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-002 - Premium Help Home And Command Desk", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-002 was not removed after completion")
}

foreach ($Forbidden in @("FeaturePage spec=PageSpec", "read_api_route: None", "debug", "raw provider payload", "fake help request", "demo help request")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("frontend forbidden scaffold/raw term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help command desk contract passed; task=HELP-002; route=GET /api/help/overview"
