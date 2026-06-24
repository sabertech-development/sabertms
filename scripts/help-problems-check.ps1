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
    'path="/help/problems"',
    'path="/help/problems/:problem_id"',
    "help-problems-surface",
    "Active issues",
    "Degraded services",
    "Provider outages",
    "Delayed syncs",
    "EDI/webhook problems",
    "Resolved archive",
    "Affected modules",
    "Severity",
    "Started time",
    "Last update",
    "Expected next update",
    "Workaround",
    "Status",
    "Problem detail",
    "/api/help/problems",
    "/api/help/problems/:problem_id"
)

$BackendTerms = @(
    '.route("/problems", get(list_help_problems))',
    '.route("/problems/:problem_id", get(get_help_problem))',
    "GET /api/help/problems",
    "GET /api/help/problems/:problem_id",
    "HelpProblemSummary",
    "HelpProblemDetail",
    "HelpProblemQuery",
    "related_module",
    "affected_capability",
    "workaround",
    "next_update",
    "resolved_timestamp",
    "customer_safe",
    "internal_incident_notes_redacted",
    "raw_diagnostics_redacted",
    "tenant_scope_enforced"
)

$RouteTerms = @(
    "HELP-009",
    "Known Issues / Problems Surface",
    "/help/problems",
    "/help/problems/:problem_id",
    "GET /api/help/problems",
    "GET /api/help/problems/:problem_id",
    "help_009_status: problems_implemented"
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

Require-Terms -Name "frontend app" -Content $App -Terms @('path="/help/problems"', 'path="/help/problems/:problem_id"')
Require-Terms -Name "frontend help page" -Content $HelpPage -Terms ($FrontendTerms | Where-Object { $_ -notlike 'path=*' })
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-009 - Known Issues / Problems Surface", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-009 was not removed after completion")
}

foreach ($Forbidden in @("internal incident note visible", "raw diagnostic detail", "provider secret")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden problem detail: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help problems contract passed; task=HELP-009; routes=GET /api/help/problems, GET /api/help/problems/:problem_id"
