$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-master-data-governance.md'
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

$RequiredDomains = @(
    'identity_profile',
    'authority_credentials',
    'insurance_profile',
    'payment_profile',
    'operating_profile',
    'lane_and_rate_profile',
    'lifecycle_status',
    'customer_restrictions',
    'contact_directory',
    'risk_and_claims_profile'
)

$RequiredTerms = @(
    'source of truth',
    'data steward',
    'accountable owner',
    'governed field',
    'approval required',
    'governed field changes',
    'carrier_master_data_governance_unauthorized_change',
    'carrier_master_data_governance_missing_approval',
    'carrier_master_data_governance_source_of_truth_conflict',
    'carrier_master_data_governance_steward_required',
    'carrier_master_data_governance_decision',
    'carrier_master_data_governance_update'
)

$RequiredRouteDocTerms = @(
    'Carrier master data governance is documented in `docs/carriers-master-data-governance.md`',
    'scripts/carriers-master-data-governance-check.ps1',
    'carrier_master_data_governance_rules',
    'source of truth, data steward, accountable owner, governed fields, approval requirement, stable errors, and audit operation',
    'Require approval for governed field changes',
    'Audit governance decisions'
)

$RequiredFrontendTerms = @(
    'CarrierMasterDataGovernanceRule',
    'carrier_master_data_governance_rules',
    'data_domain',
    'source_of_truth',
    'data_steward',
    'accountable_owner',
    'governed_fields',
    'approval_route',
    'approval_required_for',
    'stable_error',
    'audit_operation',
    'carrier_master_data_governance_contract_defines_ownership_approval_and_audit'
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

$RequiredScriptTerms = @(
    'docs/carriers-master-data-governance.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers master data governance contract passed.'
)

foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier master data governance docs domain: $Domain"
    }
    if ($RouteDocs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier master data governance domain: $Domain"
    }
    if ($Frontend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend carrier master data governance domain: $Domain"
    }
}

foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier master data governance docs term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier master data governance docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier master data governance route: $Route"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes carrier master data governance term: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend carrier master data governance term: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier master data governance script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers master data governance contract passed.'
