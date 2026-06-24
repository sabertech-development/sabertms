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
    "help-escalation-panel",
    "Escalation state",
    "Owner",
    "Team",
    "Watcher",
    "Priority",
    "Escalation reason",
    "Customer-visible update",
    "customer-safe escalation status",
    "disabled states"
)

$BackendTerms = @(
    "HelpEscalationRequest",
    "HelpEscalationResponse",
    "help_escalation_response",
    "support_admin_required",
    "reason_capture_required",
    "tenant_request_scope_enforced",
    "handoff_audited",
    "watcher_visibility_controlled",
    "internal_escalation_notes_redacted",
    "customer_visible_note",
    "owner_team_changes",
    "watcher_changes"
)

$RouteTerms = @(
    "POST /api/help/requests/:request_id/escalate",
    "POST /api/help/requests/:request_id/handoff",
    "POST /api/help/requests/:request_id/watchers",
    "HELP-023",
    "help_023_status: escalation_handoff_implemented"
)

$DocTerms = @(
    "HELP-023",
    "controlled, visible, and auditable",
    "customer-safe status"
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

if ($Plan.IndexOf("### HELP-023 - Escalation Policy And Support Handoffs", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-023 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help escalation handoff contract passed; task=HELP-023"
