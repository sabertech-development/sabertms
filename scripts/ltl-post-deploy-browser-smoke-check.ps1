$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$doc = Join-Path $root 'docs/ltl-post-deploy-browser-smoke.md'
$spec = Join-Path $root 'e2e/ltl_post_deploy_smoke.spec.ts'
$packageJson = Join-Path $root 'package.json'
$apiRoutes = Join-Path $root 'apiroutes.md'
$releaseChecklist = Join-Path $root 'docs/ltl-release-acceptance-checklist.md'

function Assert-FileContains {
    param(
        [string] $Path,
        [string[]] $Terms
    )

    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required smoke artifact: $Path"
    }

    $content = Get-Content -LiteralPath $Path -Raw
    foreach ($term in $Terms) {
        if (-not $content.Contains($term)) {
            throw "Missing '$term' in $Path"
        }
    }
}

Assert-FileContains -Path $doc -Terms @(
    'LTL Post-Deploy Browser Smoke',
    '/ltl-orders',
    '/ltl-orders/new',
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    'LTL_DEPLOYED_SMOKE_MODE=real',
    'LTL_SMOKE_ORDER_ID',
    'npm run test:e2e:post-deploy:ltl',
    'IBM Code Engine',
    'no local web server',
    'permission-denied states',
    'credentials are redacted',
    'no demo rows',
    'release is blocked'
)

Assert-FileContains -Path $spec -Terms @(
    '/ltl-orders',
    '/ltl-orders/new',
    'PLAYWRIGHT_SKIP_WEB_SERVER',
    'LTL_DEPLOYED_SMOKE_MODE',
    'LTL_DEPLOYED_SMOKE_MUTATIONS',
    'LTL_SMOKE_ORDER_ID',
    'verifyDeployedBackendSmoke',
    "route('**/api/**'",
    'console',
    'pageerror',
    'badResponses',
    'POST /api/ltl/orders/rates',
    'POST /api/ltl/orders/:order_id/tenders',
    'POST /api/ltl/orders/:order_id/pickup/request',
    'POST /api/ltl/orders/:order_id/documents/generate',
    'POST /api/ltl/orders/:order_id/billing-handoff',
    'POST /api/ltl/orders/:order_id/claims',
    'POST /api/ltl/orders/:order_id/exceptions',
    'GET /api/ltl/orders/:order_id/carrier-invoice-audit',
    'GET /api/ltl/orders/:order_id/overcharge-disputes',
    'GET /api/ltl/orders/:order_id/closeout-checklist',
    'New Order',
    'Export',
    'Print Labels/BOL',
    'No records',
    'permission-denied',
    'ltl-orders'
)

Assert-FileContains -Path $packageJson -Terms @('test:e2e:post-deploy:ltl')
Assert-FileContains -Path $apiRoutes -Terms @(
    'LTL post-deploy browser smoke coverage',
    'docs/ltl-post-deploy-browser-smoke.md',
    'scripts/ltl-post-deploy-browser-smoke-check.ps1',
    'e2e/ltl_post_deploy_smoke.spec.ts',
    'npm run test:e2e:post-deploy:ltl',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    'LTL_DEPLOYED_SMOKE_MODE=real'
)
Assert-FileContains -Path $releaseChecklist -Terms @('LTL post-deploy browser smoke')

foreach ($path in @($doc, $spec)) {
    $content = Get-Content -LiteralPath $path -Raw
    foreach ($forbidden in @('password=', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
        if ($content.ToLowerInvariant().Contains($forbidden)) {
            throw "Forbidden credential marker '$forbidden' found in $path"
        }
    }
}

Write-Host 'LTL post-deploy browser smoke check passed.'
