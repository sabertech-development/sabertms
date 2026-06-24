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

$FrontendTerms = @("help-runbook-panel","Runbook links","Workaround steps","Entitlement-aware","enabled","disabled","trialed","unavailable","no upgrade-pressure")
$BackendTerms = @("HelpRunbook","help_runbooks","runbook_visibility","applicable_modules","entitlement_requirements","safe_workaround_steps","last_reviewed_date","internal_only_runbooks_gated","sensitive_remediation_steps_redacted","tenant_entitlements_enforced")
$RouteTerms = @("GET /api/help/runbooks","GET /api/help/runbooks/:runbook_id","HELP-032","help_032_status: runbooks_implemented")
$DocTerms = @("HELP-032","safe next actions","actual workspace entitlements")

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

if ($Plan.IndexOf("### HELP-032 - Runbooks, Workarounds, And Entitlement-Aware Guidance", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-032 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help runbooks contract passed; task=HELP-032"
