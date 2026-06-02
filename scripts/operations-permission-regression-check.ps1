$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$MatrixPath = Join-Path $Root 'docs/operations-permission-regression-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$MatrixDocs = Get-Content -Raw -LiteralPath $MatrixPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptDocs = Get-Content -Raw -LiteralPath $PSCommandPath

$RequiredMatrixDocs = @(
    'Operations Permission Regression Matrix',
    'GET /api/operations/visibility-contract',
    'GET /api/operations/command-center',
    'admin',
    'dispatcher',
    'tracking',
    'billing',
    'document owner',
    'manager',
    'customer-visible',
    'carrier-visible',
    'restricted',
    'tables',
    'inspectors',
    'exports',
    'notifications',
    'audit fields',
    'private notes',
    'contact details',
    'precise coordinates',
    'margin',
    'cost',
    'override details',
    'destructive actions',
    'operator-safe errors',
    'cross-company isolation',
    'allowlist',
    'denylist',
    'release blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-permission-regression-matrix.md',
    'scripts/operations-permission-regression-check.ps1',
    'operations_permission_regression_matrix_has_executable_gate',
    'GET /api/operations/visibility-contract',
    'GET /api/operations/command-center',
    'admin',
    'dispatcher',
    'tracking',
    'billing',
    'document owner',
    'manager',
    'customer-visible',
    'carrier-visible',
    'restricted'
)

$RequiredScriptTerms = @(
    'docs/operations-permission-regression-matrix.md',
    'apiroutes.md',
    'GET /api/operations/visibility-contract',
    'GET /api/operations/command-center',
    'operations_permission_regression_matrix_has_executable_gate',
    'Operations permission regression matrix check passed.'
)

$ForbiddenMatrixTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredMatrixDocs) {
    if ($MatrixDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "permission matrix docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "permission matrix script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenMatrixTerms) {
    if ($MatrixDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden permission matrix docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations permission regression matrix check passed.'
