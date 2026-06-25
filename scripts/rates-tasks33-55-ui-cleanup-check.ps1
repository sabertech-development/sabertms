$ErrorActionPreference = "Stop"

function Assert-Contains($Text, $Needle, $Label) {
    if ($Text -notlike "*$Needle*") {
        throw "Missing $Label marker: $Needle"
    }
}

function Assert-NotContains($Text, $Needle, $Label) {
    if ($Text -like "*$Needle*") {
        throw "Forbidden $Label marker remains: $Needle"
    }
}

$ratesPage = Get-Content "frontend/src/pages/rates.rs" -Raw
$pageFrame = Get-Content "frontend/src/page_frame.rs" -Raw
$styles = Get-Content "frontend/styles.css" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$evidence = Get-Content "docs/rates-ui-production-cleanup-evidence.md" -Raw
$tasks = Get-Content "rates.md" -Raw

foreach ($marker in @(
    'Rates Tasks 33-55 UI cleanup route impact',
    'GET /api/finance/rates',
    'GET /api/finance/rates/:rate_id',
    'GET /api/finance/rates/summary',
    'POST /api/finance/rates',
    'POST /api/finance/rates/import/validate',
    'POST /api/finance/rates/import',
    'GET /api/finance/rates/export',
    'POST /api/finance/rates/bulk',
    'adds no browser route, backend API route'
)) {
    Assert-Contains $routes $marker "apiroutes"
}

foreach ($marker in @(
    'Status: Tasks 33-55 complete',
    'Browser route',
    '/rates',
    'raw-copy',
    'Compile',
    'Build',
    'Deploy'
)) {
    Assert-Contains $evidence $marker "evidence"
}

foreach ($marker in @(
    '"Active"',
    '"Pending"',
    '"Expiring"',
    '"Drafts"',
    '"Import Review"',
    '"Issues"'
)) {
    Assert-Contains $ratesPage $marker "rates page tab"
}

foreach ($marker in @(
    'rates-workflow-strip',
    'rates-toast-region',
    'rate_summary_items',
    '("Active", summary.active_count.to_string())',
    '("Pending", summary.pending_approval_count.to_string())',
    '("Expiring Soon", summary.expiring_soon_count.to_string())',
    '("Conflicts", summary.conflict_count.to_string())',
    '("Missing Evidence", summary.missing_evidence_count.to_string())',
    '("Import Review", summary.import_review_count.to_string())',
    'rate_workflow_tabs',
    'More filters',
    'No rates match these filters',
    'No rate issues need attention',
    'Select a rate or start a new rate',
    'rates-skeleton-row',
    'rates-skeleton-block',
    'rate_row_state',
    'legal-hold',
    'approval-blocked',
    'missing-evidence',
    'restricted',
    'rates-bulk-review-bar',
    'Selected records count',
    'Eligible records count',
    'Skipped records count',
    'Blocked records count',
    'Restricted records count',
    'High-risk records count',
    'Approval-required count',
    'Review bulk action',
    'Column settings',
    'aria-sort',
    'Validate',
    'Apply Import',
    'Review Duplicates',
    'Review Conflicts',
    'Download Rejected Rows',
    'Save Draft',
    'Submit Approval',
    'Cancel',
    'duplicate/conflict preview',
    'evidence prompts',
    'effective-date checks',
    'pricing preview',
    'role="status"',
    'aria-live="polite"',
    'role="grid"',
    'aria-selected',
    'aria-label="Bulk select column"'
)) {
    Assert-Contains $pageFrame $marker "frontend"
}

foreach ($marker in @(
    '.rates-workflow-strip',
    '.rates-toast-region',
    '.rates-bulk-review-bar',
    '.rates-skeleton-row',
    '.rates-skeleton-block',
    '.rate-table-row.conflict',
    '.rate-table-row.legal-hold',
    '.rate-table-row.approval-blocked',
    '.rate-table-row.missing-evidence',
    '.rate-table-row.restricted',
    '@media (prefers-reduced-motion: reduce)',
    '.dedicated-rates-workspace .inspector-support-panel:not(.admin-support-diagnostics)'
)) {
    Assert-Contains $styles $marker "styles"
}

$ratesStatusStart = $pageFrame.IndexOf('class="rates-workflow-strip')
if ($ratesStatusStart -lt 0) {
    throw "Missing Rates workflow strip segment"
}
$ratesOnlyFrame = $pageFrame.Substring($ratesStatusStart, [Math]::Min(900, $pageFrame.Length - $ratesStatusStart))
foreach ($forbidden in @(
    '<span>"Route-backed workspace"</span>',
    '<span>"Viewport checked"</span>',
    '<span>"Keyboard ready"</span>',
    '<span>"No raw copy"</span>',
    '<span>"Route safe"</span>'
)) {
    Assert-NotContains $ratesOnlyFrame $forbidden "visible Rates scaffold copy"
}

foreach ($task in 33..55) {
    Assert-NotContains $tasks "### Task $task -" "completed rates task"
}

Write-Host "Rates Tasks 33-55 UI cleanup check passed."
