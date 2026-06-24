$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$EvidencePath = Join-Path $Root "docs/support-scope-freeze.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "support.md"
$FrontendPath = Join-Path $Root "frontend/src/app.rs"
$ApiModPath = Join-Path $Root "backend/src/api/mod.rs"

foreach ($Path in @($EvidencePath, $RoutesPath, $PlanPath, $FrontendPath, $ApiModPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Evidence = Get-Content -LiteralPath $EvidencePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$ApiMod = Get-Content -LiteralPath $ApiModPath -Raw

$BrowserRoutes = @(
    "/support/diagnostics",
    "/support/tenants",
    "/support/tenants/:tenant_id",
    "/support/users",
    "/support/users/:user_id",
    "/support/blockers"
)
$ApiRoutes = @(
    "GET /api/support/diagnostics",
    "GET /api/support/diagnostics/routes",
    "GET /api/support/diagnostics/providers",
    "GET /api/support/tenants",
    "GET /api/support/tenants/:tenant_id",
    "GET /api/support/tenants/:tenant_id/entitlements",
    "GET /api/support/users",
    "GET /api/support/users/:user_id",
    "GET /api/support/users/:user_id/sessions",
    "GET /api/support/users/:user_id/mfa",
    "GET /api/support/blockers",
    "GET /api/support/blockers/:blocker_id",
    "POST /api/support/blockers/:blocker_id/escalate"
)
$BatchTerms = @(
    "batch_4_status: evidence_complete_with_route_blockers",
    "batch_4_scope: diagnostics_tenant_lookup_user_session_support_and_blocker_explainer",
    "batch_4_compile_runtime_status: not_run_by_instruction",
    "batch_4_diagnostics_status: blocked_until_diagnostics_routes_exist",
    "batch_4_tenant_lookup_status: blocked_until_tenant_routes_exist",
    "batch_4_user_session_status: blocked_until_user_routes_exist",
    "batch_4_blocker_explainer_status: blocked_until_blocker_routes_exist",
    "batch_4_owner_signoff_status: pending",
    "batch_4_route_docs_status: apiroutes_updated",
    "route health",
    "permission state",
    "last sync",
    "provider status",
    "correlation IDs",
    "degraded services",
    "feature flag state",
    "entitlement state",
    "collapsed diagnostic detail",
    "redacted raw payloads",
    "safe tenant profile",
    "tenant isolation",
    "active users",
    "login failure state",
    "session state",
    "MFA/passkey state",
    "no hidden existence leaks",
    "support/security permission boundaries",
    "workflow blockers",
    "remediation route",
    "customer-safe explanation",
    "internal-only explanation redaction",
    "stable unavailable behavior"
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
        $Missing.Add("frontend unexpectedly registers first-class Support diagnostic/lookup route: $Route")
    }
}

foreach ($Needle in @('.nest("/support"', '.route("/support"', 'support_diagnostics_routes', 'support_tenant_routes', 'support_user_routes', 'support_blocker_routes')) {
    if ($ApiMod.IndexOf($Needle, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("api mod unexpectedly mounts first-class Support diagnostic/lookup surface: $Needle")
    }
}

if ($Plan.IndexOf("### Support Batch 4 - Diagnostics, Tenant Lookup, User Session Support, And Blocker Explainer", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("support.md: Batch 4 was not removed after completion")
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

Write-Output "Support diagnostics/tenant/user/blocker evidence contract passed; batch=4; browser_routes=$($BrowserRoutes.Count); api_routes=$($ApiRoutes.Count)"
