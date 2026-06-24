$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$EvidencePath = Join-Path $Root "docs/help-scope-readiness.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"
$FrontendAppPath = Join-Path $Root "frontend/src/app.rs"
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$ApiModPath = Join-Path $Root "backend/src/api/mod.rs"

foreach ($Path in @($EvidencePath, $RoutesPath, $PlanPath, $FrontendAppPath, $HelpPagePath, $ApiModPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Evidence = Get-Content -LiteralPath $EvidencePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw
$FrontendApp = Get-Content -LiteralPath $FrontendAppPath -Raw
$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$ApiMod = Get-Content -LiteralPath $ApiModPath -Raw

$BrowserRoutes = @(
    "/help",
    "/help/articles",
    "/help/articles/:article_id",
    "/help/requests",
    "/help/requests/new",
    "/help/requests/:request_id",
    "/help/problems",
    "/help/problems/:problem_id",
    "/help/status",
    "/help/search"
)

$ApiRoutes = @(
    "GET /api/help/overview",
    "GET /api/help/articles",
    "GET /api/help/articles/:article_id",
    "GET /api/help/search",
    "GET /api/help/requests",
    "POST /api/help/requests",
    "GET /api/help/requests/:request_id",
    "PATCH /api/help/requests/:request_id",
    "POST /api/help/requests/:request_id/comments",
    "POST /api/help/requests/:request_id/attachments",
    "GET /api/help/problems",
    "GET /api/help/problems/:problem_id",
    "GET /api/help/status"
)

$ContractTerms = @(
    "help_001_status: route_inventory_complete",
    "help_001_scope: help_route_inventory_and_scope_contract",
    "help_001_compile_runtime_status: not_run_by_instruction",
    "help_001_current_frontend_status: scaffolded_feature_page",
    "help_001_current_backend_status: no_first_class_help_api_family",
    "help_001_route_docs_status: apiroutes_updated",
    "scaffolded",
    "read_api_route: None",
    "authenticated session",
    "tenant scope",
    "user scope",
    "request ownership",
    "attachment access scope",
    "CSRF on mutations",
    "idempotency on retryable writes",
    "audit",
    "redaction"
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

Require-Terms -Name "evidence" -Content $Evidence -Terms ($BrowserRoutes + $ApiRoutes + $ContractTerms)
Require-Terms -Name "apiroutes" -Content $Routes -Terms ($BrowserRoutes + $ApiRoutes + $ContractTerms)
Require-Terms -Name "frontend app" -Content $FrontendApp -Terms @('path="/help"', 'help::HelpPage')
Require-Terms -Name "help page route surface" -Content $HelpPage -Terms @(
    "HelpPage",
    "Help",
    "Support",
    "New Request",
    "HELP_OVERVIEW_API_ROUTE"
)
Require-Terms -Name "api mod starter support adjacent" -Content $ApiMod -Terms @(
    "starter_support_routes",
    "help_routes",
    '.nest("/help", help_routes())',
    "GET",
    "/api/starter-tms/support"
)

foreach ($Route in @("/help/requests/:request_id", "/help/problems", "/help/problems/:problem_id", "/help/status")) {
    if ($FrontendApp.IndexOf("path=`"$Route`"", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing.Add("frontend app missing implemented Help route: $Route")
    }
}

if ($Plan.IndexOf("### HELP-001 - Help Route Inventory And Scope Contract", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-001 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help route inventory contract passed; task=HELP-001; target_browser_routes=$($BrowserRoutes.Count); target_api_routes=$($ApiRoutes.Count)"
