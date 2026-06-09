$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-role-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Required = @(
    'ShipperRoleMatrixEntry',
    'shipper_role_matrix_entries',
    'role_key',
    'operator_role',
    'default_permissions',
    'restricted_fields',
    'allowed_actions',
    'denied_actions',
    'stable_error',
    'Define roles for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users',
    'Map each role to shipper permissions',
    'Document restricted fields by role',
    'Add permission matrix tests',
    'shipper_role_matrix_permission_denied',
    'docs/shippers-role-matrix.md',
    'scripts/shippers-role-matrix-check.ps1',
    'Shippers role matrix contract passed.'
)

$Missing = @()
foreach ($Term in $Required) {
    if (-not $Docs.Contains($Term)) { $Missing += "docs: $Term" }
    if (-not $RouteDocs.Contains($Term)) { $Missing += "apiroutes: $Term" }
    if (-not $Frontend.Contains($Term)) { $Missing += "frontend: $Term" }
    if (-not $ScriptSource.Contains($Term)) { $Missing += "script: $Term" }
}

foreach ($Role in @('dispatcher','customer_operations','carrier_operations','warehouse_operations','compliance','admin','read_only')) {
    if (-not $Docs.Contains($Role)) { $Missing += "docs role: $Role" }
    if (-not $RouteDocs.Contains($Role)) { $Missing += "apiroutes role: $Role" }
    if (-not $Frontend.Contains($Role)) { $Missing += "frontend role: $Role" }
}

if ($Missing.Count -gt 0) {
    throw "Shippers role matrix contract failed: $($Missing -join '; ')"
}

Write-Output 'Shippers role matrix contract passed.'
