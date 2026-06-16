$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RunbookPath = Join-Path $Root 'docs/tasks-runbook.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Runbook = Get-Content -Raw -LiteralPath $RunbookPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

$RequiredRunbookFragments = @(
    'Tasks runbook and recovery workflow',
    'Task queues stop updating',
    'Task counts disagree',
    'Notification failure',
    'Export failure',
    'Background job stall',
    'Source link break',
    'Diagnosis commands',
    'Route checks',
    'Rollback steps',
    'Monitoring labels',
    'Known safe retries',
    'Escalation owner',
    'Customer communication guidance',
    'task_queue_stale',
    'task_count_mismatch',
    'task_notifications_unavailable',
    'task_export_unavailable',
    'task_event_outbox_stalled',
    'related_load_unavailable',
    'GET /api/tasks',
    'GET /api/tasks/performance-targets',
    'GET /api/tasks/degradation-policy',
    'GET /api/tasks/notifications',
    'GET /api/dashboard/export?section=tasks',
    'npm run test:tasks:negative',
    'npm run test:tasks:runbook',
    'docs/tasks-monitoring-alerts.md',
    'docs/tasks-feature-degradation-policy.md',
    'docs/tasks-performance-targets.md',
    'docs/tasks-disaster-recovery-validation.md',
    'docs/migration-rollbacks/0035_task_query_indexes.sql',
    'STLoads remains the loadboard of record'
)

$RequiredRouteFragments = @(
    'Tasks runbook:',
    'docs/tasks-runbook.md',
    'scripts/tasks-runbook-recovery-check.ps1',
    'npm run test:tasks:runbook',
    'GET /api/tasks',
    'GET /api/tasks/performance-targets',
    'GET /api/tasks/degradation-policy',
    'GET /api/tasks/notifications',
    'GET /api/dashboard/export?section=tasks',
    'task_queue_stale',
    'task_count_mismatch',
    'task_notifications_unavailable',
    'task_export_unavailable',
    'task_event_outbox_stalled',
    'related_load_unavailable'
)

$RequiredPackageFragments = @(
    '"test:tasks:runbook"',
    'scripts/tasks-runbook-recovery-check.ps1'
)

$Missing = @()
foreach ($Fragment in $RequiredRunbookFragments) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "runbook: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteFragments) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredPackageFragments) {
    if ($PackageJson.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "package.json: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Tasks runbook recovery validation passed.'
