$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$HelpApiPath = Join-Path $Root "backend/src/api/help.rs"
$RoutesPath = Join-Path $Root "apiroutes.md"
$DocsPath = Join-Path $Root "docs/help-data-model-readiness.md"
$PlanPath = Join-Path $Root "help.md"

foreach ($Path in @($HelpApiPath, $RoutesPath, $DocsPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$HelpApi = Get-Content -LiteralPath $HelpApiPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Docs = Get-Content -LiteralPath $DocsPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw

$BackendTerms = @(
    "HelpStorageContract",
    "help_storage_contracts",
    "articles",
    "article_visibility",
    "requests",
    "request_comments",
    "request_attachments",
    "request_timeline_events",
    "known_issues",
    "status_notices",
    "consent_grants",
    "notification_attempts",
    "audit_events",
    "tenant_status_severity_updated_requester_module_search_indexes",
    "retention_and_purge_behavior",
    "row_level_tenant_scope_required",
    "restricted_field_redaction_required",
    "no_fake_demo_customer_records"
)

$DocTerms = @(
    "migration readiness",
    "rollback considerations",
    "seed-data policy",
    "Do not add fake/demo customer records",
    "row-level tenant scope",
    "restricted-field redaction"
)

$RouteTerms = @(
    "HELP-019",
    "Data Model And Migration Readiness",
    "help_019_status: data_model_readiness_documented",
    "no migration is added"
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

Require-Terms -Name "backend help api" -Content $HelpApi -Terms $BackendTerms
Require-Terms -Name "help data model docs" -Content $Docs -Terms $DocTerms
Require-Terms -Name "apiroutes" -Content $Routes -Terms $RouteTerms

if ($Plan.IndexOf("### HELP-019 - Data Model And Migration Readiness", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-019 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help data model readiness contract passed; task=HELP-019"
