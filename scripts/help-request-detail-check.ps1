$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$AppPath = Join-Path $Root "frontend/src/app.rs"
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($AppPath, $HelpPagePath, $HelpApiPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$App = Get-Content -LiteralPath $AppPath -Raw
$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-request-detail-inspector",
    "help-request-timeline",
    "Summary",
    "Submitter",
    "Severity",
    "Status",
    "Owner/team",
    "Related records",
    "Last update",
    "Next action",
    "Attachments",
    "Timeline",
    "Customer-safe comments",
    "/api/help/requests/:request_id",
    "/api/help/requests/:request_id/comments"
)

$BackendTerms = @(
    '"/requests/:request_id"',
    "get(get_help_request).patch(update_help_request)",
    '"/requests/:request_id/comments"',
    "post(create_help_request_comment)",
    "GET /api/help/requests/:request_id",
    "PATCH /api/help/requests/:request_id",
    "POST /api/help/requests/:request_id/comments",
    "HelpRequestDetailResponse",
    "HelpRequestUpdateRequest",
    "HelpRequestCommentRequest",
    "timeline_events",
    "request_created",
    "comment_added",
    "status_changed",
    "attachment_added",
    "escalation_added",
    "resolution_added",
    "request_closed",
    "request_reopened",
    "internal_comments_redacted",
    "private_diagnostic_context_redacted",
    "stale_conflict",
    "permission_denied"
)

$RouteTerms = @(
    "HELP-007",
    "/help/requests/:request_id",
    "GET /api/help/requests/:request_id",
    "PATCH /api/help/requests/:request_id",
    "POST /api/help/requests/:request_id/comments",
    "help_007_status: request_detail_implemented"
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

Require-Terms -Name "frontend app" -Content $App -Terms @('path="/help/requests/:request_id"')
Require-Terms -Name "frontend help page" -Content $HelpPage -Terms $FrontendTerms
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-007 - Request Detail, Timeline, Comments, And Inspector", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-007 was not removed after completion")
}

foreach ($Forbidden in @("internal comment visible", "private diagnostic context visible", "raw diagnostic detail")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden request detail term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help request detail contract passed; task=HELP-007; routes=detail-update-comments"
