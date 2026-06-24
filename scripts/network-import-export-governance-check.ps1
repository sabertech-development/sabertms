$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$ApiFiles = @(
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/assets.rs',
    'backend/src/api/locations.rs'
)

$DocFiles = @(
    'docs/customers-route-documentation.md',
    'docs/shippers-route-documentation.md',
    'docs/carriers-route-documentation.md',
    'docs/assets-route-documentation.md',
    'docs/locations-route-documentation.md'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $ApiFiles | ForEach-Object { Join-Path $Root $_ }
$RequiredFiles += $DocFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing import/export governance evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$ApiCorpus = ($ApiFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"
$DocCorpus = ($DocFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"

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

$EvidenceTerms = @(
    'Batch 10 Import, Export, Data Quality, And Master Data Governance Evidence',
    'batch_10_status: evidence_complete_with_owner_signoff_pending',
    'import_export_status: evidence_complete_with_owner_signoff_pending',
    'import_governance_status: evidence_complete_with_owner_signoff_pending',
    'export_controls_status: evidence_complete_with_owner_signoff_pending',
    'data_quality_status: evidence_complete_with_owner_signoff_pending',
    'master_data_governance_status: evidence_complete_with_owner_signoff_pending',
    'rollback_correction_status: documented_for_owner_review',
    'Import governance matrix',
    'Export controls matrix',
    'Data quality and duplicate governance matrix',
    'Master data governance matrix',
    'Dry-run/validate routes must not create records',
    'Sandbox/test records must be labeled',
    'Routes without implemented legal hold or purge coverage remain explicitly unsupported'
)

$RouteTerms = @(
    'Network Batch 10 import, export, data quality',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'POST /api/shippers/import/validate',
    'POST /api/shippers/import',
    'GET /api/shippers/export',
    'POST /api/carriers/import/validate',
    'POST /api/carriers/import',
    'GET /api/carriers/export',
    'POST /api/assets/import/validate',
    'POST /api/assets/import',
    'GET /api/assets/export',
    'POST /api/locations/import/validate',
    'POST /api/locations/import',
    'GET /api/locations/export',
    'GET /api/assets/:id/stale-data-review',
    'GET /api/assets/:id/ownership-labels',
    'GET /api/locations/:id/data-quality',
    'skipped rows',
    'duplicate blockers',
    'row caps',
    'sandbox/test record labels',
    'tenant isolation'
)

$ApiTerms = @(
    '/import',
    '/import/validate',
    '/export',
    'duplicate',
    'data-quality',
    'stale-data-review',
    'ownership-labels',
    'archive',
    'restore',
    'idempotency',
    'CSRF',
    'audit'
)

$DocTerms = @(
    'import',
    'export',
    'duplicate',
    'data-quality',
    'redaction',
    'audit',
    'CSRF',
    'idempotency',
    'legal hold',
    'purge'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms $EvidenceTerms
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RouteTerms + $EvidenceTerms)
Require-Terms -Name 'api source corpus' -Content $ApiCorpus -Terms $ApiTerms
Require-Terms -Name 'route docs corpus' -Content $DocCorpus -Terms $DocTerms

if ($NetworkPlan.Contains('### Network Batch 10 - Import, Export, Data Quality, And Master Data Governance')) {
    $Missing += 'network.md: Batch 10 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network import/export/data-governance evidence contract passed; batch=10; owner_signoff=pending'
