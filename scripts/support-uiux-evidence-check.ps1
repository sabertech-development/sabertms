$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$EvidencePath = Join-Path $Root "docs/support-scope-freeze.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PlanPath = Join-Path $Root "support.md"
$FrontendPath = Join-Path $Root "frontend/src/app.rs"
$ApiModPath = Join-Path $Root "backend/src/api/mod.rs"
$PageFramePath = Join-Path $Root "frontend/src/page_frame.rs"

foreach ($Path in @($EvidencePath, $RoutesPath, $PlanPath, $FrontendPath, $ApiModPath, $PageFramePath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Evidence = Get-Content -LiteralPath $EvidencePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw
$Plan = Get-Content -LiteralPath $PlanPath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$ApiMod = Get-Content -LiteralPath $ApiModPath -Raw
$PageFrame = Get-Content -LiteralPath $PageFramePath -Raw

$SupportBrowserRoutes = @(
    "/support",
    "/support/command-center",
    "/support/cases",
    "/support/cases/:case_id",
    "/support/diagnostics",
    "/support/tenants",
    "/support/tenants/:tenant_id",
    "/support/users",
    "/support/users/:user_id",
    "/support/blockers",
    "/support/integrations",
    "/support/corrections",
    "/support/legal-compliance",
    "/support/feedback",
    "/support/runbooks",
    "/support/evidence",
    "/support/reports",
    "/support/entitlements",
    "/support/access",
    "/support/problems",
    "/support/incidents",
    "/support/releases",
    "/support/customer-health",
    "/support/escalations",
    "/support/workarounds",
    "/support/quality",
    "/support/workforce",
    "/support/billing",
    "/support/portal",
    "/support/processing",
    "/support/automation",
    "/support/communications",
    "/support/decommissioning",
    "/support/training",
    "/support/executive-readiness",
    "/support/taxonomy",
    "/support/retention",
    "/support/localization",
    "/support/deliverability",
    "/support/abuse",
    "/support/synthetic-monitoring",
    "/support/bi"
)

$AdjacentRoutes = @("/help", "/contact-log", "/contact-log/:contact_id", "/tms", "/home")

$UiTerms = @(
    "batch_2_status: evidence_complete_with_route_blockers",
    "batch_2_scope: support_ui_ux_evidence_and_accessibility_pass",
    "batch_2_compile_runtime_status: not_run_by_instruction",
    "batch_2_browser_smoke_status: not_run_by_instruction",
    "batch_2_viewport_coverage_status: source_verified_only",
    "batch_2_accessibility_status: source_verified_only",
    "batch_2_route_docs_status: apiroutes_updated",
    "batch_2_support_workspace_status: blocked_until_first_class_support_routes_exist",
    "compact headers",
    "summary strips",
    "route-backed tables",
    "filters",
    "saved views",
    "right inspectors",
    "scoped actions",
    "confirmation modals",
    "collapsed diagnostics",
    "stable loading states",
    "stable empty states",
    "stable denied states",
    "stable degraded states",
    "stable unavailable states",
    "custody labels",
    "redaction labels",
    "no raw/debug copy",
    "desktop, laptop, tablet, and narrow/mobile",
    "no incoherent overlap",
    "keyboard navigation",
    "visible focus states",
    "modal focus trap",
    "screen-reader labels",
    "aria-label",
    "color-independent status text",
    "reduced motion",
    "route-backed state",
    "explicit unavailable state",
    "fake/demo records"
)

$Missing = New-Object System.Collections.Generic.List[string]

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing.Add("${Name}: $Term")
        }
    }
}

Require-Terms -Name "evidence" -Content $Evidence -Terms ($SupportBrowserRoutes + $AdjacentRoutes + $UiTerms)
Require-Terms -Name "apiroutes" -Content $Routes -Terms ($SupportBrowserRoutes + $AdjacentRoutes + $UiTerms)
Require-Terms -Name "registered adjacent browser routes" -Content $Frontend -Terms $AdjacentRoutes
Require-Terms -Name "shared enterprise UI contract source" -Content $PageFrame -Terms @(
    "enterprise-route-shell",
    "right inspector",
    "no visible raw route/debug text",
    "aria-label",
    "Support diagnostics",
    "Collapsed by default",
    "keyboard"
)

foreach ($Route in $SupportBrowserRoutes) {
    if ($Frontend.IndexOf("path=`"$Route`"", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("frontend unexpectedly registers first-class Support route: $Route")
    }
}

foreach ($Needle in @('.nest("/support"', '.route("/support"')) {
    if ($ApiMod.IndexOf($Needle, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing.Add("api mod unexpectedly mounts first-class Support API surface: $Needle")
    }
}

if ($Plan.IndexOf("### Support Batch 2 - Support UI/UX Evidence And Accessibility Pass", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing.Add("support.md: Batch 2 was not removed after completion")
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

Write-Output "Support UI/UX evidence contract passed; batch=2; route_blockers=$($SupportBrowserRoutes.Count); adjacent_routes=$($AdjacentRoutes.Count)"
