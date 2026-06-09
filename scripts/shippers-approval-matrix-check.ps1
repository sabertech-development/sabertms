$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-approval-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRules = @(
    'standard_low_risk_clear',
    'warehouse_medium_risk',
    'manufacturer_high_risk',
    'blocked_state_review',
    'customer_override_review',
    'carrier_restriction_review',
    'restricted_instructions_change',
    'pickup_rule_change',
    'appointment_access_override',
    'critical_risk_override'
)

$RequiredTerms = @(
    'shipper type',
    'risk level',
    'blocked state',
    'customer override',
    'carrier restriction',
    'restricted instructions',
    'pickup rule change',
    'approver role',
    'owner queue',
    'unauthorized approvals',
    'audit operation',
    'Route approvals to the correct owner',
    'Prevent unauthorized approvals',
    'Audit approval matrix changes',
    'shipper_approval_matrix_unauthorized_approval',
    'shipper_approval_matrix_warehouse_approval_required',
    'shipper_approval_matrix_compliance_approval_required',
    'shipper_approval_matrix_blocked_state_blocks_approval',
    'shipper_approval_matrix_customer_override_required',
    'shipper_approval_matrix_carrier_restriction_required',
    'shipper_approval_matrix_restricted_instruction_approval_required',
    'shipper_approval_matrix_pickup_rule_approval_required',
    'shipper_approval_matrix_access_approval_required',
    'shipper_approval_matrix_executive_approval_required',
    'shipper_approval_matrix_update'
)

$RequiredRouteDocTerms = @(
    'Shipper approval matrix is documented in `docs/shippers-approval-matrix.md`',
    'scripts/shippers-approval-matrix-check.ps1',
    'shipper_approval_matrix_rules',
    'shipper type, risk level, blocked state, customer override, carrier restriction, restricted instructions, and pickup rule changes',
    'Route approvals to the correct owner',
    'Prevent unauthorized approvals',
    'Audit approval matrix changes',
    'Shippers approval matrix contract passed.'
)

$RequiredFrontendTerms = @(
    'ShipperApprovalMatrixRule',
    'shipper_approval_matrix_rules',
    'shipper_type',
    'risk_level',
    'blocked_state',
    'customer_override',
    'carrier_restriction',
    'restricted_instructions',
    'pickup_rule_change',
    'approver_role',
    'owner_queue',
    'unauthorized_error',
    'audit_operation',
    'shipper_approval_matrix_contract_routes_approvals_prevents_unauthorized_and_audits_changes'
)

$FullShipperRoutes = @(
    'GET /api/shippers', 'POST /api/shippers', 'GET /api/shippers/export',
    'POST /api/shippers/import', 'POST /api/shippers/import/validate', 'GET /api/shippers/:id',
    'PATCH /api/shippers/:id', 'GET /api/shippers/:id/locations', 'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id', 'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences', 'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins', 'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history', 'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance', 'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups', 'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality', 'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block', 'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review', 'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete', 'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive', 'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates', 'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge', 'GET /api/shippers/:id/tasks', 'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules', 'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules', 'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules', 'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions', 'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules', 'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules', 'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements', 'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents', 'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults', 'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules', 'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts', 'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

$RequiredScriptTerms = @(
    'docs/shippers-approval-matrix.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Shippers approval matrix contract passed.'
)

$Missing = @()
foreach ($Rule in $RequiredRules) {
    if ($Docs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper approval matrix docs rule: $Rule" }
    if ($RouteDocs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes approval matrix rule: $Rule" }
    if ($Frontend.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend approval matrix rule: $Rule" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper approval matrix docs term: $Fragment" }
}
foreach ($Route in $FullShipperRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper approval matrix docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes approval matrix route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes approval matrix term: $Fragment" }
}
foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "frontend approval matrix term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper approval matrix script term: $Fragment" }
}
if ($FullShipperRoutes.Count -ne 59) { $Missing += "shipper approval matrix full route count: $($FullShipperRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers approval matrix contract passed.'
