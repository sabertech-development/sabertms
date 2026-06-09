$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-approval-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRules = @(
    'standard_low_risk_clear',
    'yard_or_terminal_medium_risk',
    'port_or_rail_high_risk',
    'blocked_state_review',
    'archived_restore_review',
    'restricted_instructions_change',
    'geofence_override_review',
    'customer_link_change',
    'carrier_link_change',
    'critical_risk_override'
)

$RequiredTerms = @(
    'location type',
    'risk level',
    'blocked state',
    'restricted instructions',
    'geofence override',
    'customer/carrier link change',
    'approver role',
    'owner queue',
    'unauthorized approvals',
    'audit operation',
    'location_approval_matrix_unauthorized_approval',
    'location_approval_matrix_yard_approval_required',
    'location_approval_matrix_compliance_approval_required',
    'location_approval_matrix_blocked_state_blocks_approval',
    'location_approval_matrix_archived_restore_required',
    'location_approval_matrix_restricted_instruction_approval_required',
    'location_approval_matrix_geofence_override_required',
    'location_approval_matrix_customer_link_approval_required',
    'location_approval_matrix_carrier_link_approval_required',
    'location_approval_matrix_executive_approval_required',
    'location_approval_matrix_update'
)

$RequiredRouteDocTerms = @(
    'Location approval matrix is documented in `docs/locations-approval-matrix.md`',
    'scripts/locations-approval-matrix-check.ps1',
    'location_approval_matrix_rules',
    'location type, risk level, blocked state, restricted instructions, geofence override, and customer/carrier link changes',
    'Route approvals to the correct owner',
    'Prevent unauthorized approvals',
    'Audit approval matrix changes'
)

$RequiredBackendTerms = @(
    'LocationApprovalMatrixRule',
    'location_approval_matrix_rules',
    'location_type',
    'risk_level',
    'blocked_state',
    'restricted_instructions',
    'geofence_override',
    'customer_carrier_link_change',
    'approver_role',
    'owner_queue',
    'unauthorized_error',
    'audit_operation',
    'location_approval_matrix_contract_routes_approvals_prevents_unauthorized_and_audits_changes'
)

$RequiredRoutes = @(
    'GET /api/locations?q={query}&limit={limit}',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block',
    'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore',
    'GET /api/locations/:id/archive',
    'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore',
    'GET /api/locations/:id/customers',
    'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$FullLocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$RequiredScriptTerms = @(
    'docs/locations-approval-matrix.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Locations approval matrix contract passed.'
)

$Missing = @()
foreach ($Rule in $RequiredRules) {
    if ($Docs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "location approval matrix docs rule: $Rule" }
    if ($RouteDocs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes approval matrix rule: $Rule" }
    if ($Backend.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend approval matrix rule: $Rule" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location approval matrix docs term: $Fragment" }
}
foreach ($Route in $RequiredRoutes + $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location approval matrix docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes approval matrix route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes approval matrix term: $Fragment" }
}
foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend approval matrix term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location approval matrix script term: $Fragment" }
}
if ($FullLocationRoutes.Count -ne 51) { $Missing += "location approval matrix full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations approval matrix contract passed.'
