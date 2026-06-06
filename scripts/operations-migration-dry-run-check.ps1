$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/operations-migration-dry-run-evidence.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$EvidencePath = Join-Path $Root 'docs/operations-production-evidence-index.md'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Evidence = Get-Content -Raw -LiteralPath $EvidencePath

$RequiredDocTerms = @(
    'Operations Migration Dry-Run Evidence',
    'current deployed revision',
    'candidate revision',
    'database migration path',
    'Operations-owned migrations',
    'ordered',
    'classified',
    'manifest-verified',
    'compatible with the deployed application revision',
    'forward-only',
    'compensating migrations',
    'restore-point',
    'recovery evidence',
    'RUN_MIGRATIONS',
    'DATABASE_SCHEMA',
    'ordering drift',
    'missing rollback classification',
    'manifest mismatch',
    'incompatible schema changes',
    'unsafe startup settings',
    'release blocked',
    'scripts/check-migration-manifest.ps1',
    'scripts/check-migration-rollback-classification.ps1',
    'scripts/operations-production-configuration-check.ps1',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability'
)

$RequiredRouteDocs = @(
    'docs/operations-migration-dry-run-evidence.md',
    'scripts/operations-migration-dry-run-check.ps1',
    'operations_migration_dry_run_evidence_has_release_gate',
    'Operations migration dry-run evidence',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/auth/session'
)

$RequiredEvidenceTerms = @(
    'Operations migration dry-run evidence',
    'docs/operations-migration-dry-run-evidence.md',
    'scripts/operations-migration-dry-run-check.ps1',
    'blocker when ordering drift, missing rollback classification, manifest mismatch, incompatible schema changes, unsafe startup settings, or missing restore-point evidence exists'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredDocTerms) {
    if ($Doc.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration dry-run doc: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredEvidenceTerms) {
    if ($Evidence.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "evidence index: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Doc.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden migration dry-run doc term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations migration dry-run evidence check passed.'
