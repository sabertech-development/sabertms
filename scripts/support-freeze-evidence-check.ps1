$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/support-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$SupportPlanPath = Join-Path $Root 'support.md'
$FrontendPath = Join-Path $Root 'frontend/src/app.rs'
$ApiModPath = Join-Path $Root 'backend/src/api/mod.rs'
$StarterSupportPath = Join-Path $Root 'backend/src/api/starter_support.rs'

foreach ($Path in @($EvidencePath, $RoutesPath, $SupportPlanPath, $FrontendPath, $ApiModPath, $StarterSupportPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Support freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$SupportPlan = Get-Content -Raw -LiteralPath $SupportPlanPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ApiMod = Get-Content -Raw -LiteralPath $ApiModPath
$StarterSupport = Get-Content -Raw -LiteralPath $StarterSupportPath

$SupportBrowserRoutes = @(
    '/support',
    '/support/command-center',
    '/support/cases',
    '/support/cases/:case_id',
    '/support/diagnostics',
    '/support/tenants',
    '/support/tenants/:tenant_id',
    '/support/users',
    '/support/users/:user_id',
    '/support/blockers',
    '/support/integrations',
    '/support/corrections',
    '/support/legal-compliance',
    '/support/feedback',
    '/support/runbooks',
    '/support/evidence',
    '/support/reports',
    '/support/entitlements',
    '/support/access',
    '/support/problems',
    '/support/incidents',
    '/support/releases',
    '/support/customer-health',
    '/support/escalations',
    '/support/workarounds',
    '/support/quality',
    '/support/workforce',
    '/support/billing',
    '/support/portal',
    '/support/processing',
    '/support/automation',
    '/support/communications',
    '/support/decommissioning',
    '/support/training',
    '/support/executive-readiness',
    '/support/taxonomy',
    '/support/retention',
    '/support/localization',
    '/support/deliverability',
    '/support/abuse',
    '/support/synthetic-monitoring',
    '/support/bi'
)

$RegisteredAdjacentRoutes = @('/help', '/contact-log', '/contact-log/:contact_id', '/tms', '/home')

$ApiRoutes = @(
    'GET /api/support',
    'GET /api/support/cases',
    'GET /api/support/diagnostics',
    'GET /api/support/tenants',
    'GET /api/support/users',
    'GET /api/starter-tms/support'
)

$EvidenceTerms = @(
    'final_freeze_status',
    'owner_signoff_status',
    'database_readiness_status',
    'compile_runtime_status',
    'route_inventory_status',
    'write_surface_decision_status',
    'case_management_status',
    'diagnostics_status',
    'tenant_lookup_status',
    'session_support_status',
    'permission_redaction_status',
    'audit_chain_of_custody_status',
    'secure_file_status',
    'observability_status',
    'Browser Route Inventory',
    'API Route Inventory',
    'Write Surface Inventory',
    'Permission Matrix',
    'Redaction Matrix',
    'Audit And Chain Of Custody Matrix',
    'Negative-Path Matrix',
    'Database Readiness',
    'Observability',
    'Owner Signoff',
    'batch_1_status: evidence_complete_with_blockers',
    'support_scope_routes_not_registered',
    'first_class_support_api_routes_not_mounted',
    'no_fake_support_records_added',
    'not_run_by_instruction'
)

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($SupportBrowserRoutes + $RegisteredAdjacentRoutes + $ApiRoutes + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($SupportBrowserRoutes + $RegisteredAdjacentRoutes + $ApiRoutes + $EvidenceTerms)
Require-Terms -Name 'frontend registered adjacent routes' -Content $Frontend -Terms $RegisteredAdjacentRoutes
Require-Terms -Name 'api mounted starter support' -Content ($ApiMod + "`n" + $StarterSupport) -Terms @(
    'starter_support_routes',
    '.merge(starter_support_routes())',
    'pub fn starter_support_routes',
    '.route("/support", get(get_starter_support))',
    'require_user',
    'message_create_enabled: false',
    'GET /api/starter-tms/support'
)

foreach ($Route in $SupportBrowserRoutes) {
    if ($Frontend.IndexOf("path=`"$Route`"", [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "frontend unexpected registered first-class support route: $Route"
    }
}

foreach ($Nest in @('.nest("/support"', '.nest("/support/cases"', '.nest("/support/diagnostics"', '.nest("/support/tenants"', '.nest("/support/users"')) {
    if ($ApiMod.IndexOf($Nest, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "api unexpected mounted first-class support family: $Nest"
    }
}

if ($SupportPlan.Contains('### Support Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell')) {
    $Missing += 'support.md: Batch 1 was not removed after completion'
}

$ForbiddenEvidenceTerms = @(
    'password=',
    'secret=',
    'token=',
    'postgres://actual',
    'raw provider payload sample',
    'fake support case',
    'demo support case'
)

foreach ($Term in $ForbiddenEvidenceTerms) {
    if ($Evidence.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "evidence forbidden term: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Support freeze evidence contract passed; batch=1; scope_browser_routes=42; confirmed_api_routes=1'
