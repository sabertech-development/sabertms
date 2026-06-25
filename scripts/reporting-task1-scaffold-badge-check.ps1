$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

if ($source -match [regex]::Escape('sales-ready-trust-strip phase6-data-trust')) {
    throw "Reporting normal view still contains production trust/proof strip."
}

foreach ($badge in @(
    'Route-backed workspace',
    'Company-scoped reports',
    'Permission-aware exports'
)) {
    if ($source -match [regex]::Escape($badge)) {
        throw "Reporting normal source still contains proof badge: $badge"
    }
}

foreach ($forbidden in @(
    'route-safe',
    'raw-copy',
    'implementation-proof'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting normal source still contains internal proof copy: $forbidden"
    }
}

foreach ($marker in @(
    'reporting-support-diagnostics',
    'enterprise-support-details',
    'if permissions.can_view_restricted',
    '<summary>"Support diagnostics"</summary>'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting support diagnostics marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_1_scaffold_badge_cleanup',
    'browser route `/reporting`',
    'GET /api/finance/reports',
    'POST /api/finance/reports/:report_key/run',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 1 marker: $marker"
    }
}

if ($tracker -match '### Task 1 - Remove Production-Visible Scaffold Badges') {
    throw "Reporting Task 1 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 1 scaffold badge cleanup check passed."
