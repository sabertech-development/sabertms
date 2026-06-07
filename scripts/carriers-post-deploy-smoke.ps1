$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/carriers-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSmokeDocs = @(
    'Carriers Post-Deploy Smoke',
    'authenticated session',
    'carrier list',
    'carrier detail',
    'contacts, compliance, insurance, documents, lanes, onboarding, and performance',
    'permission-gated rate, tax, banking, and risk-note fields',
    'GET /api/auth/session',
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'GET /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'GET /api/carriers/:id/documents',
    'GET /api/carriers/:id/lanes',
    'GET /api/carriers/:id/onboarding',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'GET /api/carriers/export',
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers?selected_id={carrier_id}',
    'release is blocked',
    'environment-provided credentials',
    'no demo records',
    'no placeholder records',
    'redacted'
)

$RequiredRouteDocs = @(
    'Carrier post-deploy smoke is documented in `docs/carriers-post-deploy-smoke.md`',
    'scripts/carriers-post-deploy-smoke.ps1',
    'authenticated session, carrier list, carrier detail, contacts, compliance, insurance, documents, lanes, onboarding, performance, and permission-gated rate, tax, banking, and risk-note fields',
    'GET /api/auth/session',
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'GET /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'GET /api/carriers/:id/documents',
    'GET /api/carriers/:id/lanes',
    'GET /api/carriers/:id/onboarding',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'GET /api/carriers/export',
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers?selected_id={carrier_id}',
    'release is blocked'
)

$RequiredScriptTerms = @(
    'CARRIERS_PUBLIC_BASE_URL',
    'CARRIERS_SMOKE_EMAIL',
    'CARRIERS_SMOKE_CARRIER_ID',
    'CARRIERS_SMOKE_REDACTED_ROLE',
    'GET /api/auth/session',
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'GET /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'GET /api/carriers/:id/documents',
    'GET /api/carriers/:id/lanes',
    'GET /api/carriers/:id/onboarding',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'GET /api/carriers/export',
    'docs/carriers-post-deploy-smoke.md',
    'apiroutes.md',
    'Carriers post-deploy smoke contract passed.'
)

$ForbiddenSmokeTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden carrier post-deploy smoke docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers post-deploy smoke contract passed.'
