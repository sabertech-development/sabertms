$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DrillPath = Join-Path $Root 'docs/operations-recovery-drill-evidence.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$DrillDocs = Get-Content -Raw -LiteralPath $DrillPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredDrillDocs = @(
    'Operations Recovery Drill Evidence',
    'quarterly restore drill',
    'timestamped evidence',
    'backup artifact',
    'restore target',
    'migration version',
    'Code Engine revision',
    'smoke results',
    'RTO',
    'RPO',
    'skipped checks',
    'blockers',
    'signoff',
    'outside the application database',
    'never contains credentials',
    'restricted payloads',
    'release blocked',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/audit',
    'GET /api/operations/exceptions',
    'GET /api/loadboard/loads',
    'GET /api/loadboard/loads/tenders',
    'GET /api/loadboard/loads/tracking',
    'powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1',
    'powershell -ExecutionPolicy Bypass -File scripts/operations-production-smoke-check.ps1'
)

$RequiredRouteDocs = @(
    'docs/operations-recovery-drill-evidence.md',
    'scripts/operations-recovery-drill-check.ps1',
    'operations_recovery_drill_evidence_has_external_evidence_gate',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/audit',
    'GET /api/operations/exceptions',
    'GET /api/loadboard/loads',
    'GET /api/loadboard/loads/tenders',
    'GET /api/loadboard/loads/tracking'
)

$ForbiddenDrillTerms = @(
    'password',
    'secret=',
    'token=',
    'authorization:',
    'connection string',
    'raw provider payload',
    'private note',
    'margin'
)

$Missing = @()
foreach ($Fragment in $RequiredDrillDocs) {
    if ($DrillDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "recovery drill docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDrillTerms) {
    if ($DrillDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden drill evidence term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations recovery drill evidence check passed.'
