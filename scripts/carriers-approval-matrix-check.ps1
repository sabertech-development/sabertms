$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-approval-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRules = @(
    'standard_low_risk_clear',
    'new_carrier_medium_risk',
    'compliance_review_required',
    'compliance_hold_blocked',
    'insurance_review_required',
    'insurance_hold_blocked',
    'customer_restricted_carrier',
    'payment_profile_unverified',
    'high_risk_or_claims',
    'do_not_use_reactivation'
)

$RequiredTerms = @(
    'carrier type',
    'risk level',
    'compliance state',
    'insurance state',
    'customer restriction',
    'payment profile state',
    'approver role',
    'owner queue',
    'unauthorized approvals',
    'audit operation',
    'carrier_approval_matrix_unauthorized_approval',
    'carrier_approval_matrix_compliance_approval_required',
    'carrier_approval_matrix_insurance_approval_required',
    'carrier_approval_matrix_customer_restriction_approval_required',
    'carrier_approval_matrix_payment_profile_approval_required',
    'carrier_approval_matrix_risk_approval_required',
    'carrier_approval_matrix_executive_approval_required',
    'carrier_approval_matrix_update'
)

$RequiredRouteDocTerms = @(
    'Carrier approval matrix is documented in `docs/carriers-approval-matrix.md`',
    'scripts/carriers-approval-matrix-check.ps1',
    'carrier_approval_matrix_rules',
    'carrier type, risk level, compliance state, insurance state, customer restriction, and payment profile state',
    'Route approvals to the correct owner',
    'Prevent unauthorized approvals',
    'Audit approval matrix changes'
)

$RequiredFrontendTerms = @(
    'CarrierApprovalMatrixRule',
    'carrier_approval_matrix_rules',
    'carrier_type',
    'risk_level',
    'compliance_state',
    'insurance_state',
    'customer_restriction',
    'payment_profile_state',
    'approver_role',
    'owner_queue',
    'unauthorized_error',
    'audit_operation',
    'carrier_approval_matrix_contract_routes_approvals_prevents_unauthorized_and_audits_changes'
)

$RequiredRoutes = @(
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/onboarding',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/export'
)

$RequiredScriptTerms = @(
    'docs/carriers-approval-matrix.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers approval matrix contract passed.'
)

$Missing = @()
foreach ($Rule in $RequiredRules) {
    if ($Docs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier approval matrix docs rule: $Rule"
    }
    if ($RouteDocs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes approval matrix rule: $Rule"
    }
    if ($Frontend.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend approval matrix rule: $Rule"
    }
}

foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier approval matrix docs term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier approval matrix docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes approval matrix route: $Route"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes approval matrix term: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend approval matrix term: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier approval matrix script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers approval matrix contract passed.'
