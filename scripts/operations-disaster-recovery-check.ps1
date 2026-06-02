$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RecoveryPath = Join-Path $Root 'docs/operations-disaster-recovery-validation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$RecoveryDocs = Get-Content -Raw -LiteralPath $RecoveryPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredRecoveryDocs = @(
    'Operations Disaster Recovery Validation',
    'backup validation',
    'restore validation',
    'RTO',
    'RPO',
    'migration rollback',
    'smoke verification',
    'audit history',
    'exception history',
    'manual recovery steps',
    'Code Engine',
    'PostgreSQL',
    'STLoads',
    'GET /api/operations/command-center',
    'GET /api/operations/audit',
    'GET /api/operations/exceptions',
    'GET /api/auth/session',
    'powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1',
    'release blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-disaster-recovery-validation.md',
    'scripts/operations-disaster-recovery-check.ps1',
    'operations_disaster_recovery_validation_has_executable_gate',
    'GET /api/operations/command-center',
    'GET /api/operations/audit',
    'GET /api/operations/exceptions',
    'GET /api/auth/session'
)

$Missing = @()
foreach ($Fragment in $RequiredRecoveryDocs) {
    if ($RecoveryDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "recovery docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations disaster recovery validation check passed.'
