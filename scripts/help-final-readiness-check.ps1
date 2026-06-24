$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$PlanPath = Join-Path $Root "help.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$DocsPath = Join-Path $Root "docs/help-scope-readiness.md"

$Checks = @(
    "help-route-inventory-check.ps1",
    "help-command-desk-check.ps1",
    "help-knowledge-base-check.ps1",
    "help-search-check.ps1",
    "help-request-list-check.ps1",
    "help-new-request-check.ps1",
    "help-request-detail-check.ps1",
    "help-attachments-check.ps1",
    "help-problems-check.ps1",
    "help-status-check.ps1",
    "help-consent-check.ps1",
    "help-permissions-check.ps1",
    "help-audit-custody-check.ps1",
    "help-notifications-check.ps1",
    "help-support-boundary-check.ps1",
    "help-accessibility-responsive-check.ps1",
    "help-states-check.ps1",
    "help-metrics-check.ps1",
    "help-data-model-readiness-check.ps1",
    "help-article-authoring-check.ps1",
    "help-article-feedback-check.ps1",
    "help-sla-check.ps1",
    "help-escalation-handoff-check.ps1",
    "help-taxonomy-duplicates-check.ps1",
    "help-communication-templates-check.ps1",
    "help-csat-quality-check.ps1",
    "help-retention-policy-check.ps1",
    "help-localization-check.ps1",
    "help-ingestion-check.ps1",
    "help-delivery-controls-check.ps1",
    "help-analytics-check.ps1",
    "help-runbooks-check.ps1"
)

foreach ($Check in $Checks) {
    $Path = Join-Path $PSScriptRoot $Check
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing Help check: $Check" }
    & powershell -ExecutionPolicy Bypass -File $Path | Write-Output
    if ($LASTEXITCODE -ne 0) {
        throw "Help check failed: $Check"
    }
}

$Plan = Get-Content -LiteralPath $PlanPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Docs = Get-Content -LiteralPath $DocsPath -Raw

$RequiredRoutes = @(
    "/help",
    "GET /api/help/overview",
    "GET /api/help/articles",
    "POST /api/help/articles",
    "GET /api/help/search",
    "GET /api/help/requests",
    "POST /api/help/requests",
    "GET /api/help/problems",
    "GET /api/help/status",
    "GET /api/help/analytics",
    "GET /api/help/runbooks"
)

$Missing = New-Object System.Collections.Generic.List[string]
foreach ($Route in $RequiredRoutes) {
    if ($Routes.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing.Add("apiroutes missing final route: $Route")
    }
}

foreach ($Term in @(
    "help_033_status: final_readiness_gate_passed",
    "customer-safe support front door",
    "Remaining blockers"
)) {
    if ($Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing.Add("readiness docs: $Term")
    }
}

if ($Plan.IndexOf("### HELP-033 - Final Help Route Documentation And Readiness Gate", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-033 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help final readiness gate passed; task=HELP-033"
