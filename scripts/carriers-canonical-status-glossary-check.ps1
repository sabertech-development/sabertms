$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-canonical-status-glossary.md'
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

$RequiredStatuses = @(
    'onboarding',
    'active',
    'inactive',
    'blocked',
    'compliance_hold',
    'insurance_hold',
    'do_not_use',
    'archived',
    'restored',
    'compliance_clear',
    'compliance_review',
    'compliance_hold',
    'insurance_clear',
    'insurance_review',
    'insurance_hold',
    'packet_not_started',
    'packet_in_progress',
    'packet_ready',
    'packet_approved',
    'payment_unverified',
    'payment_review',
    'payment_verified',
    'fraud_clear',
    'fraud_review',
    'fraud_blocked',
    'assignment_eligible',
    'assignment_blocked',
    'assignment_override_available'
)

$RequiredCategories = @(
    'lifecycle',
    'compliance',
    'insurance',
    'onboarding',
    'payment',
    'fraud',
    'assignment eligibility'
)

$RequiredFrontendTerms = @(
    'CarrierCanonicalStatus',
    'carrier_canonical_status_glossary',
    'carrier_canonical_status_label',
    'machine_status',
    'operator_label',
    'status_category',
    'allowed_transitions',
    'carrier_canonical_status_glossary_contract_maps_labels_categories_and_transitions'
)

$RequiredDocTerms = @(
    'Carrier Canonical Status Glossary',
    'machine status',
    'operator-facing label',
    'allowed transitions',
    'lifecycle, compliance, insurance, onboarding, payment, fraud, and assignment eligibility',
    'invalid_carrier_status',
    'carrier_status_blocked',
    'scripts/carriers-canonical-status-glossary-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier canonical status glossary is documented in `docs/carriers-canonical-status-glossary.md`',
    'scripts/carriers-canonical-status-glossary-check.ps1',
    'CarrierCanonicalStatus',
    'carrier_canonical_status_glossary',
    'machine status, operator-facing label, status category, and allowed transitions',
    'lifecycle, compliance, insurance, onboarding, payment, fraud, and assignment eligibility'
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

foreach ($Status in $RequiredStatuses) {
    if ($Docs.IndexOf($Status, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier canonical status docs status: $Status"
    }
    if ($RouteDocs.IndexOf($Status, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier canonical status: $Status"
    }
    if ($Frontend.IndexOf($Status, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend carrier canonical status: $Status"
    }
}

foreach ($Fragment in $RequiredCategories) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier canonical status docs category: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier canonical status frontend term: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier canonical status docs term: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes carrier canonical status term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier canonical status docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier canonical status route: $Route"
    }
}

foreach ($Fragment in @(
    'docs/carriers-canonical-status-glossary.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers canonical status glossary contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier canonical status script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers canonical status glossary contract passed.'
