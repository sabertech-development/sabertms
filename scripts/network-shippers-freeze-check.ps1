$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$SourcePath = Join-Path $Root 'backend/src/api/shippers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $SourcePath,
    $FrontendPath,
    (Join-Path $Root 'docs/shippers-route-documentation.md'),
    (Join-Path $Root 'docs/shippers-acceptance-criteria.md'),
    (Join-Path $Root 'docs/shippers-release-blockers.md'),
    (Join-Path $Root 'docs/shippers-legal-hold.md'),
    (Join-Path $Root 'docs/shippers-purge-workflow.md'),
    (Join-Path $Root 'docs/shippers-api-subscriptions.md'),
    (Join-Path $Root 'docs/shippers-webhook-delivery-history.md'),
    (Join-Path $Root 'docs/shippers-privacy-security-review.md'),
    (Join-Path $Root 'scripts/shippers-route-documentation-check.ps1'),
    (Join-Path $Root 'scripts/shippers-acceptance-criteria-check.ps1'),
    (Join-Path $Root 'scripts/shippers-release-blockers-check.ps1')
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Shippers freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$DocCorpus = @(
    'docs/shippers-route-documentation.md',
    'docs/shippers-acceptance-criteria.md',
    'docs/shippers-release-blockers.md',
    'docs/shippers-legal-hold.md',
    'docs/shippers-purge-workflow.md',
    'docs/shippers-api-subscriptions.md',
    'docs/shippers-webhook-delivery-history.md',
    'docs/shippers-privacy-security-review.md'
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
    '/shippers',
    '/shippers/:shipper_id',
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

$EvidenceTerms = @(
    'Batch 4 Shippers Production Freeze Evidence',
    'batch_4_status: evidence_complete_with_owner_signoff_pending',
    'shipper_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'Shippers lifecycle evidence',
    'Shippers write surface evidence',
    'Shippers redaction evidence',
    'Shippers import/export evidence',
    'Shippers observability and data-quality evidence',
    'Shippers unresolved blockers',
    'route-owned audit',
    'tenant-scoped lookups',
    'API/webhook secrets',
    'support diagnostics'
)

$DocTerms = @(
    'Every implemented Shippers browser route and API route must also appear in `apiroutes.md`',
    'GET /api/shippers',
    'PATCH /api/shippers/:id',
    'POST /api/shippers/import/validate',
    'POST /api/shippers/import',
    'GET /api/shippers/export',
    'duplicate',
    'legal hold',
    'purge',
    'redacted',
    'owner signoff',
    'authentication_required',
    'missing_company_scope'
)

$SourceTerms = @(
    'pub fn shipper_routes',
    '.route("/", get(list_shippers).post(create_shipper))',
    '.route("/export"',
    '.route("/import"',
    '.route("/import/validate"',
    '.route("/:id", get(get_shipper_detail).patch(update_shipper))',
    '.route("/:id/duplicate-review"',
    '.route("/:id/merge"',
    '/:id/archive',
    '/:id/restricted-instructions',
    'shipper_idempotency_middleware'
)

$FrontendTerms = @(
    '/api/shippers',
    'filter',
    'inspector',
    'Import',
    'Export',
    'aria-label',
    'role="grid"',
    'shipper_can_export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'shipper docs' -Content $DocCorpus -Terms $DocTerms
Require-Terms -Name 'shipper source' -Content $Source -Terms $SourceTerms
Require-Terms -Name 'shipper frontend' -Content $Frontend -Terms $FrontendTerms

if ($NetworkPlan.Contains('### Network Batch 4 - Shippers Production Freeze')) {
    $Missing += 'network.md: Batch 4 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network Shippers freeze evidence contract passed; batch=4; owner_signoff=pending'
