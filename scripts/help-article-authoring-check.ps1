$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$DocsPath = Join-Path $Root "docs/help-scope-readiness.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $HelpApiPath, $RoutesPath, $DocsPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Docs = Get-Content -LiteralPath $DocsPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-authoring-panel",
    "Draft",
    "Preview",
    "Publish",
    "Archive",
    "Restore",
    "Rollback",
    "Version history",
    "Approval state",
    "published tenant-safe content"
)

$BackendTerms = @(
    "HelpArticleAuthoringResponse",
    "HelpArticleVersion",
    "help_article_authoring_response",
    "help_content_admin_required",
    "help-content-admin",
    "support-admin",
    "csrf_required",
    "idempotency_required",
    "article_version_history",
    "draft",
    "in_review",
    "approved",
    "published",
    "archived",
    "rejected",
    "rollback_target",
    "unapproved_drafts_hidden_from_customer_help",
    "internal_only_notes_hidden_from_customer_help"
)

$RouteTerms = @(
    "POST /api/help/articles",
    "PATCH /api/help/articles/:article_id",
    "POST /api/help/articles/:article_id/submit-review",
    "POST /api/help/articles/:article_id/approve",
    "POST /api/help/articles/:article_id/publish",
    "POST /api/help/articles/:article_id/archive",
    "POST /api/help/articles/:article_id/rollback",
    "HELP-020",
    "help_020_status: article_authoring_implemented"
)

$DocTerms = @(
    "HELP-020",
    "safely authored, approved, versioned, published, archived, and rolled back",
    "published-only customer rendering"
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
Require-Terms -Name "help readiness docs" -Content $Docs -Terms $DocTerms

if ($Plan.IndexOf("### HELP-020 - Article Authoring, Versioning, And Approval Workflow", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-020 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help article authoring contract passed; task=HELP-020"
