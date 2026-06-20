$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RoutesPath = Join-Path $Root 'apiroutes.md'
$AppPath = Join-Path $Root 'frontend/src/app.rs'

if (-not (Test-Path -LiteralPath $RoutesPath)) {
    throw "Missing route documentation: $RoutesPath"
}

if (-not (Test-Path -LiteralPath $AppPath)) {
    throw "Missing frontend route source: $AppPath"
}

$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$AppSource = Get-Content -Raw -LiteralPath $AppPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSectionTerms = @(
    'Unified Saber TMS Open Shell Route Contract',
    'supersedes the old Starter-only shell contracts for `/tms`',
    'full customer-facing enterprise TMS product surface',
    'feature gating is deferred to a later pass',
    'legacy namespace endpoints used by the unified shell until renamed',
    'website subscription/Stripe ownership is external to Saber TMS',
    'no Stripe internals or checkout implementation',
    'admin, Feature Library builder, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, and git push behavior remain blocked'
)

$RequiredRoutes = @(
    '/dashboard',
    '/operations',
    '/search',
    '/search-quality',
    '/loads',
    '/loads/new',
    '/loads/:load_id',
    '/tasks',
    '/tasks/:task_id',
    '/load-boards',
    '/load-boards/:post_id',
    '/tracking',
    '/ltl-orders',
    '/ltl-orders/:order_id',
    '/ltl-orders/new',
    '/edi',
    '/customers',
    '/customers/:customer_id',
    '/shippers',
    '/assets',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/assignments',
    '/carriers',
    '/carriers/:carrier_id/performance',
    '/carriers/:carrier_id',
    '/locations',
    '/locations/:location_id',
    '/rates',
    '/documents',
    '/documents/:document_id',
    '/document-templates',
    '/reporting',
    '/accounting',
    '/accounting/invoices/:invoice_id',
    '/factoring',
    '/carrier-payments',
    '/ifta',
    '/fuel',
    '/settings',
    '/integrations',
    '/compliance',
    '/audit',
    '/help',
    '/messages',
    '/messages/:message_id',
    '/contact-log',
    '/contact-log/:contact_id'
)

$RequiredLegacyTerms = @(
    'LEGACY/SUPERSEDED',
    '/api/starter-tms/*',
    'legacy Starter namespace',
    'not proof that `/tms` is a separate Starter product'
)

$ForbiddenCurrentDirectionTerms = @(
    'current direction: Starter-only shell',
    'current direction: normal customers must not access `/loads`',
    'current direction: normal customers must not access `/dashboard`',
    'current direction: direct `/loads` forbidden',
    'current direction: direct `/load-boards` forbidden'
)

$Missing = @()

foreach ($Fragment in $RequiredSectionTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes unified contract term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($AppSource.IndexOf("path=`"$Route`"", [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend registered route missing from app.rs: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes unified route inventory missing route: $Route"
    }
}

foreach ($Fragment in $RequiredLegacyTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes legacy namespace term: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenCurrentDirectionTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden current-direction term remains: $Fragment"
    }
}

foreach ($Fragment in @(
    'apiroutes.md',
    'frontend/src/app.rs',
    'Unified Saber TMS Open Shell Route Contract',
    'Unified Saber TMS open shell route contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "script self-check term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Unified Saber TMS open shell route contract passed.'
