$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$doc = Get-Content -Raw "docs/reporting-custom-report-policy.md"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-catalog-policy',
    'Fixed approved catalog',
    'custom report builder is not enabled'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 17 UI marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape('.reporting-catalog-policy')) {
    throw "Reporting Task 17 style marker missing."
}

foreach ($marker in @(
    'fixed, approved finance report catalog',
    'Custom report creation',
    'Not enabled: custom report builder routes',
    'Saved presets may store filter/date/export setup for approved reports only'
)) {
    if ($doc -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 17 policy doc marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_17_custom_report_policy',
    'docs/reporting-custom-report-policy.md',
    'no custom report route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 17 marker: $marker"
    }
}

if ($tracker -match '### Task 17 - Define Report Builder And Custom Report Policy') {
    throw "Reporting Task 17 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 17 custom report policy check passed."
