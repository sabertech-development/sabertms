$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/assets-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSmokeDocs = @(
    'Assets Post-Deploy Smoke',
    'authenticated session',
    'Asset list',
    'Asset detail',
    'Assignments section',
    'Maintenance section',
    'Compliance section',
    'Documents section',
    'Telematics section',
    'Permission-gated cost fields',
    'Permission-gated precise location fields',
    'credential references',
    'GET /api/auth/session',
    'GET /api/assets',
    'GET /api/assets/:id',
    'GET /api/assets/:id/assignments',
    'GET /api/assets/:id/maintenance',
    'GET /api/assets/:id/maintenance-documents',
    'GET /api/assets/:id/maintenance-hold',
    'GET /api/assets/:id/inspections',
    'GET /api/assets/:id/out-of-service',
    'GET /api/assets/:id/compliance',
    'GET /api/assets/:id/compliance-hold',
    'GET /api/assets/:id/documents',
    'GET /api/assets/:id/tracking-provider',
    'GET /api/assets/:id/telematics',
    'GET /api/assets/:id/location-history',
    'GET /api/assets/:id/utilization',
    'GET /api/assets/:id/costs',
    'GET /api/assets/:id/load-history',
    '/assets',
    '/assets?selected_id={asset_id}',
    '/assets/:asset_id/assignments',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/compliance',
    '/assets/:asset_id/documents',
    '/assets/:asset_id/tracking-provider',
    '/assets/:asset_id/telematics',
    '/assets/:asset_id/location-history',
    '/tracking?asset={unit_number}',
    '/loads?asset={unit_number}',
    'release is blocked',
    'environment-provided credentials',
    'no demo records',
    'no placeholder records',
    'redaction'
)

$RequiredRouteDocs = @(
    'Asset post-deploy smoke is documented in `docs/assets-post-deploy-smoke.md`',
    'scripts/assets-post-deploy-smoke.ps1',
    'authenticated session, asset list, asset detail, assignments, maintenance, compliance, documents, telematics, permission-gated cost fields, permission-gated precise location fields, and credential references',
    'GET /api/auth/session',
    'GET /api/assets',
    'GET /api/assets/:id',
    'GET /api/assets/:id/assignments',
    'GET /api/assets/:id/maintenance',
    'GET /api/assets/:id/maintenance-documents',
    'GET /api/assets/:id/maintenance-hold',
    'GET /api/assets/:id/inspections',
    'GET /api/assets/:id/out-of-service',
    'GET /api/assets/:id/compliance',
    'GET /api/assets/:id/compliance-hold',
    'GET /api/assets/:id/documents',
    'GET /api/assets/:id/tracking-provider',
    'GET /api/assets/:id/telematics',
    'GET /api/assets/:id/location-history',
    'GET /api/assets/:id/utilization',
    'GET /api/assets/:id/costs',
    'GET /api/assets/:id/load-history',
    '/assets',
    '/assets?selected_id={asset_id}',
    '/assets/:asset_id/assignments',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/compliance',
    '/assets/:asset_id/documents',
    '/assets/:asset_id/tracking-provider',
    '/assets/:asset_id/telematics',
    '/assets/:asset_id/location-history',
    '/tracking?asset={unit_number}',
    '/loads?asset={unit_number}',
    'release is blocked'
)

$RequiredScriptTerms = @(
    'ASSETS_PUBLIC_BASE_URL',
    'ASSETS_SMOKE_EMAIL',
    'ASSETS_SMOKE_ASSET_ID',
    'ASSETS_SMOKE_REDACTED_ROLE',
    'ASSETS_SMOKE_COST_ROLE',
    'ASSETS_SMOKE_PRECISE_LOCATION_ROLE',
    'GET /api/auth/session',
    'GET /api/assets',
    'GET /api/assets/:id',
    'GET /api/assets/:id/assignments',
    'GET /api/assets/:id/maintenance',
    'GET /api/assets/:id/compliance',
    'GET /api/assets/:id/documents',
    'GET /api/assets/:id/telematics',
    'GET /api/assets/:id/location-history',
    'GET /api/assets/:id/costs',
    'docs/assets-post-deploy-smoke.md',
    'apiroutes.md',
    'Assets post-deploy smoke contract passed.'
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
        $Missing += "asset post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset post-deploy smoke docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets post-deploy smoke contract passed.'
