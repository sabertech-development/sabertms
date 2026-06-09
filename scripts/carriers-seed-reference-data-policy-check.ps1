$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-seed-reference-data-policy.md'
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

$RequiredCategories = @(
    'carrier_types',
    'equipment_codes',
    'compliance_codes',
    'insurance_codes',
    'hold_codes',
    'onboarding_steps',
    'risk_codes'
)

$RequiredValues = @(
    'asset',
    'brokerage',
    'owner_operator',
    'dry_van',
    'reefer',
    'flatbed',
    'authority_active',
    'safety_satisfactory',
    'auto_liability',
    'cargo',
    'compliance_hold',
    'insurance_hold',
    'collect_profile',
    'verify_authority',
    'approve_packet',
    'low',
    'medium',
    'high',
    'critical'
)

$RequiredFrontendTerms = @(
    'CarrierReferenceDataPolicy',
    'carrier_seed_reference_data_policies',
    'reference_category',
    'allowed_values',
    'production_source',
    'fixture_boundary',
    'demo_data_guard',
    'data_owner',
    'stable_error',
    'carrier_seed_reference_data_policy_contract_defines_allowed_values_ownership_and_demo_guards'
)

$RequiredDocTerms = @(
    'Carrier Seed And Reference Data Policy',
    'allowed carrier types',
    'equipment codes',
    'compliance codes',
    'insurance codes',
    'hold codes',
    'onboarding steps',
    'risk codes',
    'production reference data',
    'local test fixtures',
    'Prevent demo seed data',
    'reference data ownership',
    'carrier_reference_data_invalid_value',
    'carrier_reference_data_demo_seed_forbidden',
    'scripts/carriers-seed-reference-data-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier seed and reference data policy is documented in `docs/carriers-seed-reference-data-policy.md`',
    'scripts/carriers-seed-reference-data-policy-check.ps1',
    'CarrierReferenceDataPolicy',
    'carrier_seed_reference_data_policies',
    'allowed carrier types, equipment codes, compliance codes, insurance codes, hold codes, onboarding steps, and risk codes',
    'Separate production reference data from local test fixtures',
    'Prevent demo seed data from appearing in production',
    'Document reference data ownership'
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

foreach ($Category in $RequiredCategories) {
    if ($Docs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier reference data docs category: $Category"
    }
    if ($RouteDocs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier reference data category: $Category"
    }
    if ($Frontend.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend carrier reference data category: $Category"
    }
}

foreach ($Value in $RequiredValues) {
    if ($Docs.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier reference data docs value: $Value"
    }
    if ($Frontend.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend carrier reference data value: $Value"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier reference data frontend term: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier reference data docs term: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes carrier reference data term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier reference data docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier reference data route: $Route"
    }
}

foreach ($Fragment in @(
    'docs/carriers-seed-reference-data-policy.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers seed and reference data policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier reference data script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers seed and reference data policy contract passed.'
