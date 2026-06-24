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

$FrontendTerms = @("help-ingestion-panel","Source channel","Inbound email","Webhook state","Duplicate linking","customer-safe inbound")
$BackendTerms = @("HelpIngestionRequest","HelpIngestionResponse","sender_validation","tenant_mapping","request_threading","dedupe_key","attachment_scanning","spoof_protection","signed_webhook_verification","trusted_inbound_email_verification","raw_email_webhook_payloads_redacted","inbound_channel_audited")
$RouteTerms = @("POST /api/help/ingest/email","POST /api/help/ingest/webhook","HELP-029","help_029_status: ingestion_implemented")
$DocTerms = @("HELP-029","External channels can safely create/update Help requests")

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

if ($Plan.IndexOf("### HELP-029 - Email/Webhook Ingestion And External Channel Updates", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-029 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help ingestion contract passed; task=HELP-029"
