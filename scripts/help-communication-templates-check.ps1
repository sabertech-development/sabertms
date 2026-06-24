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
    "help-template-panel",
    "Acknowledgement",
    "Clarification needed",
    "Workaround",
    "Escalation",
    "Resolution",
    "Closure",
    "Reopening",
    "Template preview",
    "customer-safe copy"
)

$BackendTerms = @(
    "HelpCommunicationTemplate",
    "HelpTemplateResponseRequest",
    "HelpTemplateResponse",
    "help_communication_templates",
    "validate_template_variables",
    "render_customer_safe_template",
    "internal_only_variables_redacted",
    "template_render_audited",
    "credentials_raw_payloads_internal_route_names_private_diagnostics_blocked",
    "notification_attempt"
)

$RouteTerms = @(
    "GET /api/help/communication-templates",
    "POST /api/help/requests/:request_id/template-response",
    "HELP-025",
    "help_025_status: communication_templates_implemented"
)

$DocTerms = @(
    "HELP-025",
    "consistent customer-safe updates",
    "approved templates"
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

if ($Plan.IndexOf("### HELP-025 - Customer Communication Templates And Canned Responses", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-025 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help communication templates contract passed; task=HELP-025"
