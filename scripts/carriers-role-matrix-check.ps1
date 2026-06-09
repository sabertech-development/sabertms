$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-role-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $FrontendPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRoles = @(
    'dispatcher',
    'carrier_sales',
    'compliance',
    'accounting',
    'claims',
    'admin',
    'read_only'
)

$RequiredPermissions = @(
    'carriers.read',
    'carriers.create',
    'carriers.update',
    'carriers.contact',
    'carriers.compliance',
    'carriers.insurance',
    'carriers.rate',
    'carriers.export',
    'carriers.claims',
    'carriers.admin'
)

$RequiredRestrictedFields = @(
    'tax_id',
    'banking_profile',
    'remittance_address',
    'risk_notes',
    'claim_amount',
    'linehaul_rate',
    'accessorial_terms',
    'sensitive_contact'
)

$RequiredFrontendTerms = @(
    'CarrierRoleMatrixEntry',
    'carrier_role_matrix_entries',
    'role_key',
    'operator_role',
    'default_permissions',
    'restricted_fields',
    'allowed_actions',
    'denied_actions',
    'stable_error',
    'carrier_role_matrix_contract_maps_roles_permissions_restricted_fields_and_routes'
)

$RequiredDocTerms = @(
    'Carrier Role Matrix',
    'dispatcher',
    'carrier sales',
    'compliance',
    'accounting',
    'claims',
    'admin',
    'read-only',
    'restricted fields',
    'permission matrix',
    'carrier_role_matrix_permission_denied',
    'scripts/carriers-role-matrix-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier role matrix is documented in `docs/carriers-role-matrix.md`',
    'scripts/carriers-role-matrix-check.ps1',
    'CarrierRoleMatrixEntry',
    'carrier_role_matrix_entries',
    'dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users',
    'Map each role to carrier permissions',
    'Document restricted fields by role'
)

$RequiredRoutes = @(
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    'GET /api/carriers',
    'GET /api/carriers/export',
    'POST /api/carriers',
    'POST /api/carriers/import',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents',
    'POST /api/carriers/:id/documents',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes',
    'POST /api/carriers/:id/lanes',
    'PATCH /api/carriers/:id/lanes/:lane_id',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/packet',
    'PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history',
    'GET /api/carriers/:id/tender-history',
    'GET /api/carriers/:id/communication-history',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents',
    'PUT /api/carriers/:id/claims-incidents'
)

foreach ($Role in $RequiredRoles) {
    if ($Docs.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier role matrix docs role: $Role" }
    if ($RouteDocs.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier role matrix role: $Role" }
    if ($Frontend.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend carrier role matrix role: $Role" }
}

foreach ($Permission in $RequiredPermissions) {
    if ($Docs.IndexOf($Permission, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier role matrix docs permission: $Permission" }
    if ($Frontend.IndexOf($Permission, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend carrier role matrix permission: $Permission" }
}

foreach ($Field in $RequiredRestrictedFields) {
    if ($Docs.IndexOf($Field, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier role matrix docs restricted field: $Field" }
    if ($Frontend.IndexOf($Field, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend carrier role matrix restricted field: $Field" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier role matrix frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier role matrix docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes carrier role matrix term: $Fragment" }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier role matrix docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier role matrix route: $Route" }
}

foreach ($Fragment in @(
    'docs/carriers-role-matrix.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers role matrix contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier role matrix script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers role matrix contract passed.'
