$ErrorActionPreference = "Stop"

$doc = Get-Content "docs/rates-accessibility-browser-evidence.md" -Raw
$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$markers = @(
    '/rates',
    'desktop',
    'laptop',
    'narrow',
    'mobile-adjacent',
    'keyboard navigation',
    'focus order',
    'visible focus states',
    'accessible names',
    'table semantics',
    'modal focus trap',
    'restored focus',
    'reduced-motion support',
    'responsive inspector behavior',
    'empty',
    'loading',
    'no-results',
    'denied',
    'degraded',
    'failed',
    'stale-version',
    'conflict',
    'approval-blocked',
    'import-failed',
    'export-empty',
    'support-denied',
    'kill-switch-disabled',
    'legal-hold-blocked'
)

foreach ($marker in $markers) {
    if ($doc -notlike "*$marker*") {
        throw "Missing accessibility doc marker: $marker"
    }
}

foreach ($marker in @('finance_rate_accessibility_browser_evidence_context', 'targeted_browser_checks_without_full_build', 'full_build_not_required_without_approval')) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend accessibility marker: $marker"
    }
}

foreach ($marker in @('aria-label', 'role="grid"', 'aria-selected', 'inspector', 'rate_tab_empty_state')) {
    if ($frontend -notlike "*$marker*") {
        throw "Missing frontend accessibility marker: $marker"
    }
}

foreach ($marker in @('Rates Task 32 accessibility and browser evidence route impact', 'rates-accessibility-browser-evidence', 'adds no API route', 'does not run full builds')) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 32 - Implement Accessibility And Browser Evidence*") {
    throw "Task 32 still present in rates.md"
}

Write-Host "Rates Task 32 accessibility browser evidence check passed."
