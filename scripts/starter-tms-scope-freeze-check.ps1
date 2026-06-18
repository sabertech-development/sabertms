$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$AppPath = Join-Path $Root 'frontend/src/app.rs'
$FeaturePath = Join-Path $Root 'frontend/src/features.rs'
$ShellPath = Join-Path $Root 'frontend/src/pages/tms_shell.rs'
$StylesPath = Join-Path $Root 'frontend/styles.css'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FreezePath = Join-Path $Root 'docs/starter-tms-scope-freeze.md'
$ShellDocsPath = Join-Path $Root 'docs/tms-shell.md'
$PackagePath = Join-Path $Root 'package.json'

$Missing = @()
foreach ($Path in @($AppPath, $FeaturePath, $ShellPath, $StylesPath, $RoutesPath, $FreezePath, $ShellDocsPath, $PackagePath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing file: $Path"
    }
}

$App = if (Test-Path -LiteralPath $AppPath) { Get-Content -Raw -LiteralPath $AppPath } else { '' }
$Features = if (Test-Path -LiteralPath $FeaturePath) { Get-Content -Raw -LiteralPath $FeaturePath } else { '' }
$Shell = if (Test-Path -LiteralPath $ShellPath) { Get-Content -Raw -LiteralPath $ShellPath } else { '' }
$Styles = if (Test-Path -LiteralPath $StylesPath) { Get-Content -Raw -LiteralPath $StylesPath } else { '' }
$Routes = if (Test-Path -LiteralPath $RoutesPath) { Get-Content -Raw -LiteralPath $RoutesPath } else { '' }
$Freeze = if (Test-Path -LiteralPath $FreezePath) { Get-Content -Raw -LiteralPath $FreezePath } else { '' }
$ShellDocs = if (Test-Path -LiteralPath $ShellDocsPath) { Get-Content -Raw -LiteralPath $ShellDocsPath } else { '' }
$Package = if (Test-Path -LiteralPath $PackagePath) { Get-Content -Raw -LiteralPath $PackagePath } else { '' }

$RequiredAppTerms = @(
    '<Route path="/" view=splash::SplashPage/>',
    '<Route path="/tms" view=tms_shell::TmsShellPage/>',
    '<Route path="/home" view=tms_shell::TmsShellPage/>',
    'authenticated_root_redirect_target',
    'protected_auth_redirect_target',
    'tms_route_gate_copy',
    'Opening Saber TMS',
    'RedirectToCustomerShell',
    'feature_for_browser_path'
)

$RequiredFeatureTerms = @(
    'id: "tms_shell"',
    'browser_route: "/tms"',
    'customer_shell_visible: true',
    'feature_library_visible: false',
    'status: FeatureStatus::Frozen',
    'is_frozen: true'
)

$RequiredShellTerms = @(
    'role="navigation"',
    'aria-label="Build load workflow"',
    'aria-pressed',
    'aria-current',
    'aria-live',
    'aria-busy',
    'aria-invalid',
    'aria-describedby',
    'STARTER_TMS_PANEL_HEADING_ID',
    'STARTER_TMS_VALIDATION_SUMMARY_ID',
    'STARTER_TMS_MILEAGE_STATUS_ID',
    'focus_starter_tms_field',
    'STARTER_PICKUP_DATALIST_ID',
    'STARTER_DROPOFF_DATALIST_ID',
    'starter_mileage_action_disabled',
    'Recovered saved draft on this device.'
)

$RequiredStyleTerms = @(
    '.tms-shell-page :focus-visible',
    '.starter-field input:focus',
    'scroll-margin-top',
    'overflow-wrap: anywhere',
    'touch-action: manipulation',
    '@media (max-width: 1100px)',
    '@media (max-width: 820px)',
    '@media (max-width: 520px)',
    '@media (prefers-reduced-motion: reduce)',
    'grid-template-columns: 1fr',
    'minmax(0, 1fr)',
    'min-height: 46px'
)

$RequiredRouteTerms = @(
    'Starter TMS scope freeze',
    'docs/starter-tms-scope-freeze.md',
    'scripts/starter-tms-scope-freeze-check.ps1',
    'POST /api/starter-tms/observability/events',
    'GET /api/starter-tms/observability/diagnostics',
    'GET /api/auth/session',
    'POST /api/auth/logout',
    'GET /api/places/autocomplete',
    'GET /api/places/distance',
    'POST /api/loadboard/loads',
    'deferred non-Starter features'
)

$RequiredFreezeTerms = @(
    'Starter TMS Scope Freeze',
    'Date: 2026-06-18',
    'Status: frozen',
    '/tms',
    '/home',
    'GET /api/auth/session',
    'POST /api/auth/logout',
    'GET /api/places/autocomplete',
    'GET /api/places/distance',
    'POST /api/loadboard/loads',
    'POST /api/starter-tms/observability/events',
    'GET /api/starter-tms/observability/diagnostics',
    'keyboard navigation',
    'focus visibility',
    'aria labels',
    'live regions',
    'mobile layout',
    'tablet layout',
    'autocomplete',
    'mileage states',
    'draft recovery',
    'no overlapping UI',
    'deferred non-Starter features',
    'release is blocked'
)

foreach ($Term in $RequiredAppTerms) {
    if ($App.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "app: $Term"
    }
}
foreach ($Term in $RequiredFeatureTerms) {
    if ($Features.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "features: $Term"
    }
}
foreach ($Term in $RequiredShellTerms) {
    if ($Shell.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shell: $Term"
    }
}
foreach ($Term in $RequiredStyleTerms) {
    if ($Styles.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "styles: $Term"
    }
}
foreach ($Term in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Term"
    }
}
foreach ($Term in $RequiredFreezeTerms) {
    if ($Freeze.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "freeze docs: $Term"
    }
}

$ForbiddenCustomerShellTerms = @(
    'Load Boards',
    'Tracking',
    'LTL Orders',
    'Accounting',
    'Search Quality',
    'sabertech.admin.access',
    'raw_payloads_included',
    '/observability/diagnostics'
)
$ProductionShell = ($Shell -split '#\[cfg\(test\)\]')[0]
foreach ($Term in $ForbiddenCustomerShellTerms) {
    if ($ProductionShell.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "customer shell leaked hidden term: $Term"
    }
}

if ($ShellDocs.IndexOf('Starter TMS Batch 08', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'docs/tms-shell.md: Starter TMS Batch 08'
}
if ($Package.IndexOf('test:starter-tms:freeze', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'package.json: test:starter-tms:freeze'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Starter TMS scope freeze check passed.'
