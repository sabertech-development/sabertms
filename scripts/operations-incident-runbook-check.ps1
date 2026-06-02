$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RunbookPath = Join-Path $Root 'docs/operations-incident-response-runbook.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Runbook = Get-Content -Raw -LiteralPath $RunbookPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredFragments = @(
    'Operations Incident Response Runbook',
    'diagnosis',
    'owner escalation',
    'rollback',
    'smoke tests',
    'customer-safe status language',
    'Code Engine',
    'database',
    'STLoads',
    'EDI',
    'tracking',
    'document',
    'auth',
    '/operations',
    '/dashboard',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/operations/audit',
    'GET /api/operations/activity',
    'GET /api/operations/retention-policy',
    'POST /api/operations/legal-holds',
    'do not expose credentials',
    'next update',
    'incident record template'
)

$RequiredRouteDocs = @(
    'docs/operations-incident-response-runbook.md',
    'scripts/operations-incident-runbook-check.ps1',
    'operations_incident_response_runbook_has_required_coverage',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/operations/audit',
    'GET /api/operations/activity',
    'GET /api/operations/retention-policy',
    'POST /api/operations/legal-holds'
)

$Missing = @()
foreach ($Fragment in $RequiredFragments) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "runbook: $Fragment"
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

Write-Output 'Operations incident response runbook check passed.'
