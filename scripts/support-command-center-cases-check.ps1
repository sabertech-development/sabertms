$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$EvidencePath = Join-Path $Root "docs/support-scope-freeze.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "support.md"
$FrontendPath = Join-Path $Root "frontend/src/app.rs"
$ApiModPath = Join-Path $Root "backend/src/api/mod.rs"

foreach ($Path in @($EvidencePath, $RoutesPath, $PlanPath, $FrontendPath, $ApiModPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Evidence = Get-Content -LiteralPath $EvidencePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$ApiMod = Get-Content -LiteralPath $ApiModPath -Raw

$BrowserRoutes = @("/support", "/support/command-center", "/support/cases", "/support/cases/:case_id")
$ApiRoutes = @(
    "GET /api/support",
    "GET /api/support/command-center",
    "GET /api/support/cases",
    "POST /api/support/cases",
    "GET /api/support/cases/:case_id",
    "PATCH /api/support/cases/:case_id",
    "POST /api/support/cases/:case_id/notes",
    "GET /api/support/cases/:case_id/timeline",
    "POST /api/support/cases/:case_id/escalations",
    "POST /api/support/cases/:case_id/resolve",
    "POST /api/support/cases/:case_id/reopen"
)
$BatchTerms = @(
    "batch_3_status: evidence_complete_with_route_blockers",
    "batch_3_scope: support_command_center_and_case_management",
    "batch_3_compile_runtime_status: not_run_by_instruction",
    "batch_3_route_backing_status: blocked_until_case_routes_exist",
    "batch_3_case_lifecycle_status: blocked_until_case_routes_exist",
    "batch_3_owner_signoff_status: pending",
    "batch_3_route_docs_status: apiroutes_updated",
    "route-backed case queues",
    "severity rollups",
    "owner rollups",
    "customer impact rollups",
    "related tenant, user, load, document, payment, provider, and integration links",
    "case create/update",
    "severity change",
    "owner assignment",
    "status change",
    "support notes",
    "redacted private notes",
    "attachments",
    "timeline audit",
    "escalation",
    "resolution",
    "reopen",
    "SLA impact",
    "stable validation errors",
    "stable conflict errors",
    "stable permission-denied errors",
    "support permission",
    "tenant scope",
    "case scope",
    "CSRF on mutations",
    "idempotency on retryable writes",
    "reason capture",
    "route-owned audit",
    "redaction decisions",
    "rate limits",
    "stable denied behavior"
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

Require-Terms -Name "evidence" -Content $Evidence -Terms ($BrowserRoutes + $ApiRoutes + $BatchTerms)
Require-Terms -Name "apiroutes" -Content $Routes -Terms ($BrowserRoutes + $ApiRoutes + $BatchTerms)

foreach ($Route in $BrowserRoutes) {
    if ($Frontend.IndexOf("path=`"$Route`"", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("frontend unexpectedly registers first-class Support case route: $Route")
    }
}

foreach ($Needle in @('.nest("/support"', '.route("/support"', 'support_cases_routes', 'support_command_center_routes')) {
    if ($ApiMod.IndexOf($Needle, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("api mod unexpectedly mounts first-class Support case surface: $Needle")
    }
}

if ($Plan.IndexOf("### Support Batch 3 - Support Command Center And Case Management", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("support.md: Batch 3 was not removed after completion")
}

foreach ($Forbidden in @("raw provider payload sample", "fake support case", "demo support case", "password=", "secret=", "token=")) {
    if ($Evidence.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("evidence forbidden term: $Forbidden")
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output "Support command-center/cases evidence contract passed; batch=3; browser_routes=$($BrowserRoutes.Count); api_routes=$($ApiRoutes.Count)"
