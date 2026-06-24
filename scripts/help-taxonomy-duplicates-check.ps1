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
    "help-taxonomy-panel",
    "Issue type",
    "Module",
    "Severity",
    "Impact",
    "Root-cause category",
    "Source channel",
    "Related workflow",
    "Possible duplicate requests",
    "Merge preview",
    "Keep separate"
)

$BackendTerms = @(
    "HelpRequestTaxonomy",
    "HelpDuplicateCandidate",
    "HelpDuplicateMergeResponse",
    "help_normalized_taxonomy",
    "help_duplicate_candidates",
    "duplicate_score",
    "merge_preserves_comments_attachments_timeline_audit_requester_visibility_related_records",
    "cross_tenant_duplicate_leaks_prevented",
    "stable_conflict_errors",
    "support_admin_required"
)

$RouteTerms = @(
    "GET /api/help/requests/duplicates",
    "POST /api/help/requests/:request_id/duplicates/link",
    "POST /api/help/requests/:request_id/merge",
    "POST /api/help/requests/:request_id/duplicates/suppress",
    "HELP-024",
    "help_024_status: taxonomy_duplicates_implemented"
)

$DocTerms = @(
    "HELP-024",
    "categorized consistently",
    "duplicates can be safely linked or merged"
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

if ($Plan.IndexOf("### HELP-024 - Request Categorization, Taxonomy, Duplicate Detection, And Merge", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-024 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help taxonomy duplicates contract passed; task=HELP-024"
