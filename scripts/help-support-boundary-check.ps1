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
    "help-support-boundary-panel",
    "Customer Help boundary",
    "Articles, requests, known issues, status, and safe request detail",
    "Support/admin-only affordances",
    "Internal command center hidden",
    "Diagnostics hidden",
    "Provider payloads hidden",
    "Private notes hidden"
)

$BackendTerms = @(
    "HelpSupportBoundary",
    "help_support_boundary",
    "customer_help_api_boundary",
    "internal_support_api_boundary",
    "customer_help_routes_never_return_internal_only_support_fields",
    "support_admin_only_fields_permissioned",
    "no_hidden_existence_leaks",
    "internal_command_center_redacted",
    "raw_diagnostics_redacted",
    "provider_payloads_redacted",
    "credential_state_redacted",
    "internal_owner_queues_redacted",
    "private_notes_redacted"
)

$RouteTerms = @(
    "HELP-015",
    "Admin/Support Management Boundary",
    "help_015_status: support_boundary_implemented",
    "customer Help vs internal Support boundary"
)

$DocTerms = @(
    "HELP-015",
    "customer-safe",
    "does not accidentally become the internal Support command center",
    "no hidden existence leaks"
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

if ($Plan.IndexOf("### HELP-015 - Admin/Support Management Boundary", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-015 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help support boundary contract passed; task=HELP-015"
