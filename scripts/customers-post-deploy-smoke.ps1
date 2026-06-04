$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/customers-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSmokeDocs = @(
    'Customers Post-Deploy Smoke',
    'authenticated session',
    'customer list',
    'customer detail',
    'contacts and locations',
    'permission-gated billing and credit fields',
    'GET /api/auth/session',
    'GET /api/customers',
    'GET /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'GET /api/customers/:id/locations',
    '/customers',
    '/customers/:customer_id',
    '/customers?selected_id={customer_id}',
    'release is blocked',
    'environment-provided credentials',
    'no demo records',
    'no placeholder records',
    'redacted'
)

$RequiredRouteDocs = @(
    'Customer post-deploy smoke is documented in `docs/customers-post-deploy-smoke.md`',
    'scripts/customers-post-deploy-smoke.ps1',
    'authenticated session, customer list, customer detail, contacts and locations, and permission-gated billing and credit fields',
    'GET /api/auth/session',
    'GET /api/customers',
    'GET /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'GET /api/customers/:id/locations',
    '/customers',
    '/customers/:customer_id',
    '/customers?selected_id={customer_id}',
    'release is blocked'
)

$RequiredScriptTerms = @(
    'CUSTOMERS_PUBLIC_BASE_URL',
    'CUSTOMERS_SMOKE_EMAIL',
    'CUSTOMERS_SMOKE_CUSTOMER_ID',
    'CUSTOMERS_SMOKE_REDACTED_ROLE',
    'GET /api/auth/session',
    'GET /api/customers',
    'GET /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'GET /api/customers/:id/locations',
    'docs/customers-post-deploy-smoke.md',
    'apiroutes.md',
    'Customers post-deploy smoke contract passed.'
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
        $Missing += "customer post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden customer post-deploy smoke docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers post-deploy smoke contract passed.'
