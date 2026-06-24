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
    "help-audit-custody-panel",
    "Customer-safe timeline",
    "Chain of custody",
    "Attachment custody",
    "Scan label",
    "Internal audit details hidden",
    "before/after values redacted"
)

$BackendTerms = @(
    "HelpAuditEvent",
    "HelpAttachmentCustody",
    "help_audit_event",
    "help_audit_failure_response",
    "audit_write_required_before_mutation_success",
    "customer_before_after_values_redacted",
    "actor",
    "tenant",
    "request_id",
    "route",
    "action",
    "timestamp",
    "redacted_metadata",
    "request_created",
    "request_updated",
    "comment_added",
    "attachment_added",
    "status_changed",
    "escalation_added",
    "request_closed",
    "request_reopened",
    "consent_changed",
    "attachment_accessed",
    "timeline_order"
)

$RouteTerms = @(
    "HELP-013",
    "Audit, Timeline, And Chain Of Custody",
    "help_013_status: audit_custody_implemented",
    "no new route is added"
)

$DocTerms = @(
    "HELP-013",
    "reliable audit",
    "customer-safe timeline evidence",
    "mutation success is blocked when required audit write fails"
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

if ($Plan.IndexOf("### HELP-013 - Audit, Timeline, And Chain Of Custody", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-013 was not removed after completion")
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help audit and custody contract passed; task=HELP-013"
