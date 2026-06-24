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
    "help-notification-panel",
    "Notification preference",
    "Last customer update",
    "Next expected update",
    "Customer-safe update banner",
    "Request submitted",
    "Awaiting customer",
    "Resolved"
)

$BackendTerms = @(
    "HelpNotificationPreference",
    "HelpNotificationAttempt",
    "help_notification_hooks",
    "help_notification_attempt",
    "notification_attempt_state",
    "notification_failure_reason",
    "request_submitted",
    "comment_added",
    "awaiting_customer",
    "escalated",
    "resolved",
    "closed",
    "reopened",
    "internal_only_comments_redacted_from_notifications",
    "notification_resend_rate_limited",
    "notification_attempt_audited",
    "tenant_request_scope_enforced"
)

$RouteTerms = @(
    "HELP-014",
    "Notifications And Customer Updates",
    "help_014_status: notifications_implemented",
    "no new route is added"
)

$DocTerms = @(
    "HELP-014",
    "safe, understandable request updates",
    "notification attempt state",
    "failure reason safely"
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

if ($Plan.IndexOf("### HELP-014 - Notifications And Customer Updates", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-014 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help notifications contract passed; task=HELP-014"
