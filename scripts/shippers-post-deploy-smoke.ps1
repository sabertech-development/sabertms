$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/shippers-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSmokeDocs = @(
    'Shippers Post-Deploy Smoke',
    'authenticated session',
    'shipper list',
    'shipper detail',
    'contacts',
    'pickup locations',
    'pickup rules',
    'access rules',
    'commodity rules',
    'document requirements',
    'load defaults',
    'pickup history',
    'performance sections',
    'permission-gated restricted instructions',
    'credential references',
    'GET /api/auth/session',
    'GET /api/shippers',
    'GET /api/shippers/:id',
    'GET /api/shippers/:id/contacts',
    'GET /api/shippers/:id/locations',
    'GET /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/restricted-instructions',
    '/shippers',
    '/shippers/:shipper_id',
    '/shippers?selected_id={shipper_id}',
    'release is blocked',
    'environment-provided credentials',
    'no demo records',
    'no placeholder records',
    'redacted'
)

$RequiredRouteDocs = @(
    'Shipper post-deploy smoke is documented in `docs/shippers-post-deploy-smoke.md`',
    'scripts/shippers-post-deploy-smoke.ps1',
    'authenticated session, shipper list, shipper detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance sections, permission-gated restricted instructions, and credential references',
    'GET /api/auth/session',
    'GET /api/shippers',
    'GET /api/shippers/:id',
    'GET /api/shippers/:id/contacts',
    'GET /api/shippers/:id/locations',
    'GET /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/restricted-instructions',
    '/shippers',
    '/shippers/:shipper_id',
    '/shippers?selected_id={shipper_id}',
    'release is blocked'
)

$RequiredScriptTerms = @(
    'SHIPPERS_PUBLIC_BASE_URL',
    'SHIPPERS_SMOKE_EMAIL',
    'SHIPPERS_SMOKE_SHIPPER_ID',
    'SHIPPERS_SMOKE_REDACTED_ROLE',
    'GET /api/auth/session',
    'GET /api/shippers',
    'GET /api/shippers/:id',
    'GET /api/shippers/:id/contacts',
    'GET /api/shippers/:id/locations',
    'GET /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/restricted-instructions',
    'docs/shippers-post-deploy-smoke.md',
    'apiroutes.md',
    'Shippers post-deploy smoke contract passed.'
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
        $Missing += "shipper post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden shipper post-deploy smoke docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers post-deploy smoke contract passed.'
