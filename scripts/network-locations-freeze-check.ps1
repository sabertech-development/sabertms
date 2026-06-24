$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/locations.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $SourcePath,
    $FrontendPath,
    (Join-Path $Root 'docs/locations-route-documentation.md'),
    (Join-Path $Root 'docs/locations-acceptance-criteria.md'),
    (Join-Path $Root 'docs/locations-release-blockers.md'),
    (Join-Path $Root 'docs/locations-legal-hold.md'),
    (Join-Path $Root 'docs/locations-purge-workflow.md'),
    (Join-Path $Root 'docs/locations-geocode-provider-integration.md'),
    (Join-Path $Root 'docs/locations-privacy-security-review.md'),
    (Join-Path $Root 'scripts/locations-route-documentation-check.ps1'),
    (Join-Path $Root 'scripts/locations-acceptance-criteria-check.ps1'),
    (Join-Path $Root 'scripts/locations-release-blockers-check.ps1')
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Locations freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$DocCorpus = @(
    'docs/locations-route-documentation.md',
    'docs/locations-acceptance-criteria.md',
    'docs/locations-release-blockers.md',
    'docs/locations-legal-hold.md',
    'docs/locations-purge-workflow.md',
    'docs/locations-geocode-provider-integration.md',
    'docs/locations-privacy-security-review.md'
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
    '/locations',
    '/locations/:location_id',
    'GET /api/locations',
    'POST /api/locations',
    'GET /api/locations/export',
    'POST /api/locations/import',
    'POST /api/locations/import/validate',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$EvidenceTerms = @(
    'Batch 7 Locations Production Freeze Evidence',
    'batch_7_status: evidence_complete_with_owner_signoff_pending',
    'location_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'Locations lifecycle evidence',
    'Locations write surface evidence',
    'Locations redaction evidence',
    'Locations import/export evidence',
    'Locations observability and data-quality evidence',
    'Locations unresolved blockers',
    'route-owned audit',
    'tenant-scoped lookups',
    'geocode/timezone provider boundary',
    'support diagnostics'
)

$DocTerms = @(
    'Every implemented Locations browser route and API route must also appear in `apiroutes.md`',
    'GET /api/locations',
    'PATCH /api/locations/:id',
    'POST /api/locations/import/validate',
    'POST /api/locations/import',
    'GET /api/locations/export',
    'legal hold',
    'purge',
    'redaction',
    'owner signoff',
    'authentication_required',
    'missing_company_scope'
)

$SourceTerms = @(
    'pub fn location_routes',
    '.route("/", get(list_locations).post(create_location))',
    '.route("/export"',
    '.route("/import"',
    '.route("/import/validate"',
    '.route("/:id", get(get_location).patch(update_location))',
    '/:id/geocode',
    '/:id/timezone',
    '/:id/appointment-rules',
    '/:id/access-rules',
    '/:id/restricted-instructions',
    'location_idempotency_middleware'
)

$FrontendTerms = @(
    '/api/locations',
    'filter',
    'inspector',
    'Import',
    'Export',
    'aria-label',
    'role="grid"',
    'location_can_export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'location docs' -Content $DocCorpus -Terms $DocTerms
Require-Terms -Name 'location source' -Content $Source -Terms $SourceTerms
Require-Terms -Name 'location frontend' -Content $Frontend -Terms $FrontendTerms

if ($NetworkPlan.Contains('### Network Batch 7 - Locations Production Freeze')) {
    $Missing += 'network.md: Batch 7 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network Locations freeze evidence contract passed; batch=7; owner_signoff=pending'
