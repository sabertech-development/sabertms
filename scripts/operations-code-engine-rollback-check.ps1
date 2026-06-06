$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RunbookPath = Join-Path $Root 'docs/operations-code-engine-rollback-runbook.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Runbook = Get-Content -Raw -LiteralPath $RunbookPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredRunbookTerms = @(
    'Operations Code Engine Rollback Runbook',
    'previous image',
    'previous revision',
    'active revision',
    'active image tag',
    'active image digest',
    'previous deployable revision',
    'previous deployable image',
    'rollback-readiness smoke',
    'non-destructive rollback-readiness smoke',
    'traffic',
    '100%',
    'health checks',
    'logs',
    'rollback verification',
    'rollback blockers',
    'escalate instead of rolling back',
    'ibmcloud ce application get --name',
    'ibmcloud ce revision list --application',
    'ibmcloud ce revision get --name',
    'ibmcloud ce revision logs --revision',
    'ibmcloud ce revision events --revision',
    'ibmcloud ce application update',
    '--image',
    '--wait',
    'Invoke-WebRequest',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/command-center?limit=25',
    'GET /api/operations/observability',
    'does not expose credentials, tokens, database URLs, private notes, margin, cost, or restricted customer data',
    '/operations',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    '/document-templates',
    'database compatibility',
    'STLoads provider status',
    'customer-safe status language'
)

$RequiredRouteDocs = @(
    'docs/operations-code-engine-rollback-runbook.md',
    'scripts/operations-code-engine-rollback-check.ps1',
    'operations_code_engine_rollback_runbook_has_command_coverage',
    'rollback-readiness smoke',
    'non-destructive rollback-readiness smoke',
    'active revision',
    'active image tag',
    'active image digest',
    'previous deployable revision',
    'previous deployable image',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/operations/audit',
    'GET /api/operations/activity',
    'GET /api/loadboard/loads',
    'GET /api/loadboard/loads/tenders',
    'GET /api/loadboard/loads/tracking'
)

$ForbiddenRunbookTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredRunbookTerms) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "rollback runbook: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenRunbookTerms) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden rollback runbook term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations Code Engine rollback runbook check passed.'
