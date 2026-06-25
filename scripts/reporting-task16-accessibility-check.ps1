$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$doc = Get-Content -Raw "docs/reporting-interaction-accessibility-qa.md"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'aria-live="polite"',
    'aria-label=format!("Apply preset {}"',
    'aria-label=format!("Delete preset {}"',
    'aria-label=format!("Toggle favorite for {}"',
    'aria-label=format!("Select {} to run"',
    'aria-label=format!("Review {}"',
    'aria-label=format!("Export {}"',
    'aria-label=format!("Rerun {}"',
    'aria-describedby="reporting-date-from-error"',
    'aria-describedby="reporting-date-to-error"',
    'aria-pressed=card.favorite.to_string()'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 16 accessibility source marker missing: $marker"
    }
}

foreach ($marker in @(
    'Keyboard report selection',
    'Date shortcuts',
    'Run and export actions',
    'Saved presets',
    'Async announcements',
    'Reduced motion and zoom'
)) {
    if ($doc -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 16 QA doc marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_16_accessibility_qa',
    'docs/reporting-interaction-accessibility-qa.md',
    'Browser route `/reporting`',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 16 marker: $marker"
    }
}

if ($tracker -match '### Task 16 - Add Reporting Interaction Accessibility QA') {
    throw "Reporting Task 16 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 16 accessibility QA check passed."
