$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$SourcePath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $SourcePath,
    $FrontendPath,
    (Join-Path $Root 'docs/assets-route-documentation.md'),
    (Join-Path $Root 'docs/assets-acceptance-criteria.md'),
    (Join-Path $Root 'docs/assets-release-blockers.md'),
    (Join-Path $Root 'docs/assets-legal-hold.md'),
    (Join-Path $Root 'docs/assets-purge-workflow.md'),
    (Join-Path $Root 'docs/assets-telematics-webhook-intake.md'),
    (Join-Path $Root 'docs/assets-accounting-linkage.md'),
    (Join-Path $Root 'scripts/assets-route-documentation-check.ps1'),
    (Join-Path $Root 'scripts/assets-acceptance-criteria-check.ps1'),
    (Join-Path $Root 'scripts/assets-release-blockers-check.ps1')
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Assets freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$DocCorpus = @(
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'docs/assets-release-blockers.md',
    'docs/assets-legal-hold.md',
    'docs/assets-purge-workflow.md',
    'docs/assets-telematics-webhook-intake.md',
    'docs/assets-accounting-linkage.md'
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
    '/assets',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/assignments',
    'GET /api/assets',
    'GET /api/assets/export',
    'POST /api/assets',
    'POST /api/assets/import/validate',
    'POST /api/assets/import',
    'GET /api/assets/:id',
    'PATCH /api/assets/:id',
    'GET /api/assets/:id/assignments',
    'POST /api/assets/:id/assignments',
    'PATCH /api/assets/:id/assignments/:assignment_id',
    'GET /api/assets/:id/maintenance',
    'POST /api/assets/:id/maintenance',
    'PATCH /api/assets/:id/maintenance/:maintenance_id',
    'GET /api/assets/:id/shop-appointments',
    'POST /api/assets/:id/shop-appointments',
    'PATCH /api/assets/:id/shop-appointments/:appointment_id',
    'GET /api/assets/:id/telematics',
    'POST /api/assets/telematics/webhooks/:provider',
    'GET /api/assets/:id/legal-hold',
    'PUT /api/assets/:id/legal-hold',
    'GET /api/assets/:id/costs',
    'PUT /api/assets/:id/costs'
)

$EvidenceTerms = @(
    'Batch 6 Assets Production Freeze Evidence',
    'batch_6_status: evidence_complete_with_owner_signoff_pending',
    'asset_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'Assets lifecycle evidence',
    'Assets write surface evidence',
    'Assets redaction evidence',
    'Assets import/export evidence',
    'Assets observability and data-quality evidence',
    'Assets unresolved blockers',
    'route-owned audit',
    'tenant-scoped lookups',
    'telematics/provider data',
    'support diagnostics'
)

$DocTerms = @(
    'Every implemented Assets route must be represented in `apiroutes.md`',
    'GET /api/assets',
    'PATCH /api/assets/:id',
    'POST /api/assets/import/validate',
    'POST /api/assets/import',
    'GET /api/assets/export',
    'legal hold',
    'purge',
    'redaction',
    'owner signoff',
    'authentication_required',
    'missing_company_scope'
)

$SourceTerms = @(
    'pub fn asset_routes',
    '.route("/", get(list_assets).post(create_asset))',
    '.route("/export"',
    '.route("/import"',
    '.route("/import/validate"',
    '.route("/:id", get(get_asset_detail).patch(update_asset))',
    '/:id/assignments',
    '/:id/maintenance',
    '/:id/shop-appointments',
    '/:id/legal-hold',
    '/:id/costs',
    'ASSET_CSRF_TOKEN',
    'idempotency'
)

$FrontendTerms = @(
    '/api/assets',
    'filter',
    'inspector',
    'Export',
    'aria-label',
    'role="grid"',
    'asset_can_export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'asset docs' -Content $DocCorpus -Terms $DocTerms
Require-Terms -Name 'asset source' -Content $Source -Terms $SourceTerms
Require-Terms -Name 'asset frontend' -Content $Frontend -Terms $FrontendTerms

if ($NetworkPlan.Contains('### Network Batch 6 - Assets Production Freeze')) {
    $Missing += 'network.md: Batch 6 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network Assets freeze evidence contract passed; batch=6; owner_signoff=pending'
