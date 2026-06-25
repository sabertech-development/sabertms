$ErrorActionPreference = "Stop"

$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    '@media (max-width: 1320px)',
    '@media (max-width: 1180px)',
    '@media (max-width: 980px)',
    '@media (max-width: 720px)',
    '@media (max-width: 540px)',
    '.reporting-workspace .feature-layout',
    'grid-template-columns: minmax(0, 1fr);',
    '.reporting-workspace .enterprise-right-inspector',
    'max-height: none;',
    'overflow: visible;',
    '.reporting-run-history-row button'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 13 responsive style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_13_responsive_behavior',
    'Browser route `/reporting`',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 13 marker: $marker"
    }
}

if ($tracker -match '### Task 13 - Define Responsive Reporting Behavior') {
    throw "Reporting Task 13 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 13 responsive behavior check passed."
