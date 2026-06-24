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
    "help-learn-surface",
    "help-category-grid",
    "help-role-filters",
    "help-article-list",
    "help-recommended-articles",
    "Loads",
    "Tracking",
    "Documents",
    "Load Boards",
    "LTL",
    "EDI",
    "Billing",
    "Admin",
    "Getting Started",
    "dispatcher",
    "admin",
    "finance",
    "carrier ops",
    "customer ops",
    "Estimated reading time",
    "Updated",
    "Published",
    "Article inspector",
    "/api/help/articles",
    "/api/help/articles/:article_id"
)

$BackendTerms = @(
    'get(list_help_articles).post(create_help_article)',
    "get(get_help_article).patch(update_help_article)",
    "GET /api/help/articles",
    "GET /api/help/articles/:article_id",
    "HelpArticleSummary",
    "HelpArticleDetail",
    "HelpArticleQuery",
    "category",
    "role",
    "module",
    "status",
    "updated_range",
    "tenant_safe",
    "internal_only",
    "not_found",
    "support_only_fields_redacted",
    "require_user"
)

$RouteTerms = @(
    "HELP-003",
    "Knowledge Base / Learn Surface",
    "GET /api/help/articles",
    "GET /api/help/articles/:article_id",
    "help_003_status: knowledge_base_implemented",
    "tenant-safe articles",
    "internal-only article redaction"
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

if ($Plan.IndexOf("### HELP-003 - Knowledge Base / Learn Surface", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-003 was not removed after completion")
}

foreach ($Forbidden in @("raw provider payload", "internal support note visible", "fake article", "demo article")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden article/raw term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help knowledge base contract passed; task=HELP-003; routes=GET /api/help/articles, GET /api/help/articles/:article_id"
