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
    'path="/help/status"',
    "help-status-surface",
    "Module health",
    "Provider health",
    "Sync state",
    "Degraded service notices",
    "Maintenance windows",
    "Last refreshed",
    "Status service unavailable",
    "Open known issue",
    "New request",
    "Healthy",
    "Degraded",
    "Unavailable",
    "Maintenance",
    "Delayed",
    "Unknown",
    "/api/help/status"
)

$BackendTerms = @(
    '.route("/status", get(get_help_status))',
    "GET /api/help/status",
    "HelpStatusResponse",
    "HelpServiceStatus",
    "module_health",
    "provider_health",
    "sync_state",
    "degraded_service_notices",
    "maintenance_windows",
    "last_refreshed",
    "status_service_state",
    "customer_safe",
    "internal_diagnostics_redacted",
    "provider_payloads_redacted",
    "credentials_redacted",
    "raw_error_text_redacted",
    "stack_traces_redacted",
    "route_internals_redacted",
    "correlation_details_redacted",
    "rate_limit_state"
)

$RouteTerms = @(
    "HELP-010",
    "Status And Degraded Service Notices",
    "/help/status",
    "GET /api/help/status",
    "help_010_status: status_surface_implemented"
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

Require-Terms -Name "frontend app" -Content $App -Terms @('path="/help/status"')
Require-Terms -Name "frontend help page" -Content $HelpPage -Terms ($FrontendTerms | Where-Object { $_ -ne 'path="/help/status"' })
Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-010 - Status And Degraded Service Notices", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-010 was not removed after completion")
}

foreach ($Forbidden in @("raw error text visible", "stack trace visible", "provider payload visible", "credential value")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden status detail: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help status contract passed; task=HELP-010; route=GET /api/help/status"
