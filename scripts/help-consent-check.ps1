$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpPagePath = Join-Path $Root "frontend/src/pages/help.rs"
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpPagePath, $HelpApiPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$HelpPage = Get-Content -LiteralPath $HelpPagePath -Raw
$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$FrontendTerms = @(
    "help-consent-panel",
    "Workspace inspection consent",
    "What support can inspect",
    "What remains private",
    "Consent expires",
    "Consent state",
    "Grant",
    "Denied",
    "Expired",
    "Revoked",
    "No misleading access claims"
)

$BackendTerms = @(
    "HelpInspectionConsent",
    "consent_state",
    "consent_grant",
    "consent_denial",
    "consent_expiration",
    "consent_revoked",
    "audit_metadata",
    "diagnostic_access_without_valid_consent_denied",
    "sensitive_workspace_data_redacted",
    "private_workspace_data_redacted",
    "authenticated_submitter_required"
)

$RouteTerms = @(
    "HELP-011",
    "Workspace Inspection Consent And Privacy Controls",
    "help_011_status: consent_controls_implemented",
    "request-scoped inspection consent"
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

if ($Plan.IndexOf("### HELP-011 - Workspace Inspection Consent And Privacy Controls", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-011 was not removed after completion")
}

foreach ($Forbidden in @("support can inspect everything", "unlimited access", "private data exposed")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden consent claim: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help consent contract passed; task=HELP-011"
