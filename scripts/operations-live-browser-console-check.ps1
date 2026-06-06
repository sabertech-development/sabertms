$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/operations-live-browser-console-check.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$EvidencePath = Join-Path $Root 'docs/operations-production-evidence-index.md'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Evidence = Get-Content -Raw -LiteralPath $EvidencePath

$RequiredDocTerms = @(
    'Operations Live Browser Console Check',
    'authenticated browser session',
    '/operations',
    'uncaught browser errors',
    'WASM panics',
    'disposed-signal errors',
    'failed-resource loops',
    'raw 403 spam',
    'auth redirect loops',
    'refresh',
    'queue tabs',
    'filters',
    'sort preference',
    'row selection',
    'inspector rendering',
    'export controls',
    'sanitized console evidence',
    'sanitized screenshots',
    'credentials, cookies, tokens, private notes, margin, cost, or restricted customer data',
    'release blocked',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'POST /api/operations/exports',
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    'npm run test:e2e:operations'
)

$RequiredRouteDocs = @(
    'docs/operations-live-browser-console-check.md',
    'scripts/operations-live-browser-console-check.ps1',
    'operations_live_browser_console_check_has_repeatable_gate',
    'live browser-console Operations check',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'POST /api/operations/exports',
    '/operations'
)

$RequiredEvidenceTerms = @(
    'live browser-console Operations check',
    'docs/operations-live-browser-console-check.md',
    'scripts/operations-live-browser-console-check.ps1',
    'blocker when console errors, WASM panics, disposed signals, failed-resource loops, auth loops, raw 403 spam, or broken Operations controls appear'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'cookie:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredDocTerms) {
    if ($Doc.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "browser console doc: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredEvidenceTerms) {
    if ($Evidence.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "evidence index: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Doc.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden browser console doc term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations live browser console check passed.'
