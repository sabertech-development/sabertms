$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$GatePath = Join-Path $Root 'docs/operations-browser-accessibility-gates.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$GateDocs = Get-Content -Raw -LiteralPath $GatePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredGateDocs = @(
    'Operations Browser Support And Accessibility Gates',
    'Chrome',
    'Edge',
    'Firefox',
    'Safari',
    'iPadOS Safari',
    'Android Chrome',
    'WCAG 2.2 AA',
    'keyboard access',
    'focus visibility',
    'contrast',
    'reduced motion',
    'screen-reader labels',
    'dense operations tables',
    'narrow screens',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    '/document-templates',
    '/customers',
    '/carriers',
    '/shippers',
    '/locations',
    '/assets',
    'manual QA',
    'release blocked',
    'no placeholder data',
    'no browser-invented records'
)

$RequiredRouteDocs = @(
    'docs/operations-browser-accessibility-gates.md',
    'scripts/operations-browser-accessibility-check.ps1',
    'operations_browser_accessibility_gates_cover_supported_matrix_and_workflows',
    'Chrome',
    'Edge',
    'Firefox',
    'Safari',
    'WCAG 2.2 AA',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    '/document-templates',
    '/customers',
    '/carriers',
    '/shippers',
    '/locations',
    '/assets'
)

$Missing = @()
foreach ($Fragment in $RequiredGateDocs) {
    if ($GateDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "gate docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations browser accessibility check passed.'
