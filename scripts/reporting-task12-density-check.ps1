$ErrorActionPreference = "Stop"

$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    '.reporting-workspace',
    'gap: 10px;',
    '.reporting-workflow-step',
    'min-height: 70px;',
    'padding: 9px 10px;',
    '.reporting-state-model',
    '.reporting-presets-panel',
    '.reporting-metadata-summary',
    '.reporting-catalog-card',
    '.reporting-run-history-section'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 12 density style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_12_visual_density',
    'Browser route `/reporting`',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 12 marker: $marker"
    }
}

if ($tracker -match '### Task 12 - Apply Reporting Visual Density And Spacing Pass') {
    throw "Reporting Task 12 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 12 density check passed."
