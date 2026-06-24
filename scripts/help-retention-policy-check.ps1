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

$FrontendTerms = @("help-retention-panel","Retention state","Legal hold","Purge preview","Purge disabled","Export state","customer-safe data retention")
$BackendTerms = @("HelpRetentionPolicy","HelpRetentionActionResponse","help_retention_policy","retention_eligibility","legal_hold_blocking","purge_preview","purge_denial","export_redaction","purge_never_removes_required_audit_legal_hold_data","legal_compliance_admin_required")
$RouteTerms = @("POST /api/help/requests/:request_id/legal-hold","POST /api/help/requests/:request_id/purge-preview","POST /api/help/requests/:request_id/purge","GET /api/help/requests/:request_id/export","HELP-027","help_027_status: retention_policy_implemented")
$DocTerms = @("HELP-027","retention, legal hold, purge, and export controls")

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

if ($Plan.IndexOf("### HELP-027 - Retention, Legal Hold, Purge, And Export Policy", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-027 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help retention policy contract passed; task=HELP-027"
