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

$StateTerms = @(
    "help-state-panel",
    "loading",
    "empty",
    "no permission",
    "unavailable",
    "degraded",
    "failed request",
    "stale data",
    "upload scan pending",
    "upload blocked",
    "conflict",
    "safe next action"
)

$BackendTerms = @(
    "HelpStableState",
    "help_stable_states",
    "stable_error_code",
    "stable_error_message",
    "validation",
    "denied",
    "not_found",
    "conflict",
    "unavailable",
    "rate_limited",
    "scan_pending",
    "scan_blocked",
    "unsupported_file",
    "normalize_denied_and_redacted_responses",
    "avoid_cross_tenant_existence_leaks"
)

$RouteTerms = @(
    "HELP-017",
    "Stable Error, Empty, Loading, And Degraded States",
    "help_017_status: stable_states_implemented",
    "no new route is added"
)

$DocTerms = @(
    "HELP-017",
    "never looks broken or scaffolded",
    "empty, denied, delayed, or unavailable"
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

Require-Terms -Name "frontend help page" -Content $HelpPage -Terms $StateTerms
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms
Require-Terms -Name "help readiness docs" -Content $Docs -Terms $DocTerms

if ($Plan.IndexOf("### HELP-017 - Stable Error, Empty, Loading, And Degraded States", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-017 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help stable states contract passed; task=HELP-017"
