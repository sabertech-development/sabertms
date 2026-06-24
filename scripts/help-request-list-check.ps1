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
    "help-request-queue",
    "help-request-filters",
    "help-request-table",
    "Request",
    "Title",
    "Type",
    "Severity",
    "Status",
    "Affected module",
    "Submitter",
    "Owner/team",
    "Last update",
    "SLA / next action",
    "Related record",
    "No support requests yet",
    "/api/help/requests"
)

$BackendTerms = @(
    '.route("/requests", get(list_help_requests).post(create_help_request))',
    "GET /api/help/requests",
    "HelpRequestQuery",
    "HelpRequestListResponse",
    "HelpRequestSummary",
    "page",
    "limit",
    "sort",
    "status",
    "severity",
    "module",
    "owner",
    "submitter",
    "date",
    "text",
    "tenant_visibility_enforced",
    "request_visibility_enforced",
    "restricted_fields_redacted",
    "internal_fields_redacted",
    "stable_empty_state"
)

$RouteTerms = @(
    "HELP-005",
    "Support Request List And Tracking",
    "GET /api/help/requests",
    "help_005_status: request_list_implemented",
    "tenant-scoped pagination",
    "request visibility"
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

if ($Plan.IndexOf("### HELP-005 - Support Request List And Tracking", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("help.md: HELP-005 was not removed after completion")
}

foreach ($Forbidden in @("fake help request", "demo help request", "private internal note visible", "raw diagnostic detail")) {
    if ($HelpPage.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or
        $HelpApi.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("forbidden request/raw term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Help request list contract passed; task=HELP-005; route=GET /api/help/requests"
