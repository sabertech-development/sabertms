$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$SourcePath = Join-Path $Root 'backend/src/api/carriers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $SourcePath,
    $FrontendPath,
    (Join-Path $Root 'docs/carriers-route-documentation.md'),
    (Join-Path $Root 'docs/carriers-acceptance-criteria.md'),
    (Join-Path $Root 'docs/carriers-release-blockers.md'),
    (Join-Path $Root 'docs/carriers-legal-hold.md'),
    (Join-Path $Root 'docs/carriers-purge-workflow.md'),
    (Join-Path $Root 'docs/carriers-remittance-banking-verification.md'),
    (Join-Path $Root 'docs/carriers-factoring-payment-profile.md'),
    (Join-Path $Root 'docs/carriers-privacy-security-review.md'),
    (Join-Path $Root 'scripts/carriers-route-documentation-check.ps1'),
    (Join-Path $Root 'scripts/carriers-acceptance-criteria-check.ps1'),
    (Join-Path $Root 'scripts/carriers-release-blockers-check.ps1')
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Carriers freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$DocCorpus = @(
    'docs/carriers-route-documentation.md',
    'docs/carriers-acceptance-criteria.md',
    'docs/carriers-release-blockers.md',
    'docs/carriers-legal-hold.md',
    'docs/carriers-purge-workflow.md',
    'docs/carriers-remittance-banking-verification.md',
    'docs/carriers-factoring-payment-profile.md',
    'docs/carriers-privacy-security-review.md'
) | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }
$DocCorpus = $DocCorpus -join "`n"

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

$RoutesToCheck = @(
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
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge'
)

$EvidenceTerms = @(
    'Batch 5 Carriers Production Freeze Evidence',
    'batch_5_status: evidence_complete_with_owner_signoff_pending',
    'carrier_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'Carriers lifecycle evidence',
    'Carriers write surface evidence',
    'Carriers redaction evidence',
    'Carriers import/export evidence',
    'Carriers observability and data-quality evidence',
    'Carriers unresolved blockers',
    'route-owned audit',
    'tenant-scoped lookups',
    'remittance/banking',
    'support diagnostic data'
)

$DocTerms = @(
    'Every implemented Carriers browser route and API route must also appear in `apiroutes.md`',
    'GET /api/carriers',
    'PATCH /api/carriers/:id',
    'POST /api/carriers/import/validate',
    'POST /api/carriers/import',
    'GET /api/carriers/export',
    'duplicate',
    'legal hold',
    'purge',
    'redaction',
    'owner signoff',
    'authentication_required',
    'missing_company_scope'
)

$SourceTerms = @(
    'pub fn carrier_routes',
    '.route("/", get(list_carriers).post(create_carrier))',
    '.route("/export"',
    '.route("/import"',
    '.route("/import/validate"',
    '.route("/:id", get(get_carrier).patch(update_carrier))',
    '/:id/compliance',
    '/:id/insurance',
    '/:id/authority',
    '.route("/:id/performance"',
    '/:id/duplicate-review',
    '.route("/:id/merge"',
    'CARRIER_CSRF_TOKEN',
    'idempotency'
)

$FrontendTerms = @(
    '/api/carriers',
    'filter',
    'inspector',
    'Import',
    'Export',
    'aria-label',
    'role="grid"',
    'carrier_can_export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'carrier docs' -Content $DocCorpus -Terms $DocTerms
Require-Terms -Name 'carrier source' -Content $Source -Terms $SourceTerms
Require-Terms -Name 'carrier frontend' -Content $Frontend -Terms $FrontendTerms

if ($NetworkPlan.Contains('### Network Batch 5 - Carriers Production Freeze')) {
    $Missing += 'network.md: Batch 5 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network Carriers freeze evidence contract passed; batch=5; owner_signoff=pending'
