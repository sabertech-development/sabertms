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
    "help-feedback-panel",
    "Was this helpful?",
    "Helpful",
    "Not helpful",
    "Optional reason",
    "Outdated article report",
    "Missing information",
    "Related workflow",
    "Thank-you state",
    "support/admin-only quality"
)

$BackendTerms = @(
    "HelpArticleFeedbackRequest",
    "HelpArticleFeedbackResponse",
    "HelpArticleFeedbackSummaryResponse",
    "help_article_feedback_summary",
    "helpful_score",
    "not_helpful_reasons",
    "outdated_reports",
    "article_quality_signals",
    "tenant_user_scope_required",
    "feedback_rate_limited",
    "free_text_feedback_redacted",
    "feedback_submission_audited"
)

$RouteTerms = @(
    "POST /api/help/articles/:article_id/feedback",
    "GET /api/help/articles/:article_id/feedback-summary",
    "HELP-021",
    "help_021_status: article_feedback_implemented"
)

$DocTerms = @(
    "HELP-021",
    "safe feedback loop",
    "quality signal"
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

if ($Plan.IndexOf("### HELP-021 - Article Feedback And Quality Loop", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-021 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help article feedback contract passed; task=HELP-021"
