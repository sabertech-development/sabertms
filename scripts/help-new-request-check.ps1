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
    "help-new-request-drawer",
    "Issue type",
    "Affected module",
    "Urgency / customer impact",
    "Related record",
    "Details and files",
    "Review and submit",
    "load/order ID",
    "user/email",
    "provider",
    "event time",
    "document ID",
    "billing reference",
    "EDI reference",
    "Draft preserved locally",
    "Submit disabled until required fields are complete",
    "Final review",
    "/api/help/requests"
)

$BackendTerms = @(
    '.route("/requests", get(list_help_requests).post(create_help_request))',
    "POST /api/help/requests",
    "HelpRequestCreateRequest",
    "HelpRequestCreateResponse",
    "issue_type",
    "affected_module",
    "severity",
    "description",
    "related_record_reference",
    "contact_preference",
    "workspace_inspection_consent",
    "csrf_required",
    "idempotency_key_required",
    "rate_limit_state",
    "audit_event",
    "timeline_seed_event",
    "route_target",
    "customer_cannot_set_internal_owner_or_status",
    "validation_errors"
)

$RouteTerms = @(
    "HELP-006",
    "New Request Guided Intake",
    "POST /api/help/requests",
    "help_006_status: new_request_intake_implemented",
    "CSRF",
    "idempotency",
    "audit event"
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

if ($Plan.IndexOf("### HELP-006 - New Request Guided Intake", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-006 was not removed after completion")
}

foreach ($Forbidden in @("internal owner input", "internal status input", "raw payload value", "debug request")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden new-request term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help new request contract passed; task=HELP-006; route=POST /api/help/requests"
