$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-data-retention-policy.md'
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
    'profile',
    'contacts',
    'compliance',
    'insurance',
    'documents',
    'lanes',
    'rates',
    'onboarding',
    'performance',
    'payment',
    'fraud_screening',
    'communications',
    'audit'
)

$RequiredFrontendTerms = @(
    'CarrierDataRetentionPolicy',
    'carrier_data_retention_policies',
    'data_domain',
    'retention_period',
    'retention_trigger',
    'legal_hold_override',
    'purge_eligibility',
    'data_owner',
    'stable_error',
    'carrier_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility'
)

$RequiredDocTerms = @(
    'Carrier Data Retention Policy',
    'retention periods',
    'legal hold overrides',
    'purge eligibility',
    'retention classification',
    'carrier_retention_legal_hold_active',
    'carrier_retention_not_satisfied',
    'carrier_retention_purge_not_eligible',
    'scripts/carriers-data-retention-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier data retention policy is documented in `docs/carriers-data-retention-policy.md`',
    'scripts/carriers-data-retention-policy-check.ps1',
    'CarrierDataRetentionPolicy',
    'carrier_data_retention_policies',
    'profile, contacts, compliance, insurance, documents, lanes, rates, onboarding, performance, payment, fraud screening, communications, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility'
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

foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier retention docs domain: $Domain" }
    if ($RouteDocs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier retention domain: $Domain" }
    if ($Frontend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend carrier retention domain: $Domain" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier retention frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier retention docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes carrier retention term: $Fragment" }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier retention docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier retention route: $Route" }
}

foreach ($Fragment in @(
    'docs/carriers-data-retention-policy.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers data retention policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier retention script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers data retention policy contract passed.'
