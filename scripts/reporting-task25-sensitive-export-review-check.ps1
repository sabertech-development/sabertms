$ErrorActionPreference = "Stop"

function Assert-Contains {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )

    $content = Get-Content -Raw -Path $Path
    if ($content -notmatch [regex]::Escape($Pattern)) {
        throw "Missing ${Label} in ${Path}: ${Pattern}"
    }
}

function Assert-NotContains {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )

    $content = Get-Content -Raw -Path $Path
    if ($content -match [regex]::Escape($Pattern)) {
        throw "Unexpected ${Label} in ${Path}: ${Pattern}"
    }
}

$backend = "backend/src/api/finance_reports.rs"
$domain = "backend/src/domain/reporting.rs"
$smoke = "backend/src/api/mod.rs"
$frontend = "frontend/src/pages/reporting.rs"
$styles = "frontend/styles.css"
$doc = "docs/reporting-sensitive-export-review.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/runs/:run_id/export-review',
    '/runs/:run_id/export-review/:review_id/approve',
    '/runs/:run_id/export-review/:review_id/reject',
    'create_finance_report_export_review',
    'approve_finance_report_export_review',
    'reject_finance_report_export_review',
    'decide_finance_report_export_review',
    'export_review_required(&run) && !export_review_approved(&run)',
    'export_review_required',
    'export_review_risk_reasons',
    'export_review_json',
    'update_run_export_review',
    'finance_report_export_review_requested',
    'finance_report_export_review_approved',
    'finance_report_export_review_rejected',
    'finance_report_export_review_required',
    'finance_report_export_review_not_found',
    'finance_report_export_review_failed'
)) {
    Assert-Contains $backend $marker "backend sensitive export review marker"
}

foreach ($marker in @(
    'POST /api/finance/reports/runs/:run_id/export-review',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject',
    'finance_report_export_review_requested',
    'finance_report_export_review_approved',
    'finance_report_export_review_rejected',
    'finance_report_export_review_required',
    'finance_report_export_review_not_found',
    'finance_report_export_review_failed'
)) {
    Assert-Contains $domain $marker "domain sensitive export review contract"
}

foreach ($marker in @(
    '/api/finance/reports/runs/{id}/export-review',
    '/api/finance/reports/runs/{id}/export-review/{id}/approve',
    '/api/finance/reports/runs/{id}/export-review/{id}/reject'
)) {
    Assert-Contains $smoke $marker "route smoke sensitive export review"
}

foreach ($marker in @(
    'export_review: Value',
    'ReportingExportReviewRequest',
    'ReportingExportReviewDecisionRequest',
    'ReportingExportReviewResponse',
    'Request Review',
    'Approve',
    'Reject',
    'reporting-export-review-actions',
    'request_reporting_export_review',
    'approve_reporting_export_review',
    'reject_reporting_export_review',
    'reporting_export_review_route',
    'reporting_export_review_approve_route',
    'reporting_export_review_reject_route',
    'reporting_export_review_required',
    'reporting_export_review_approved',
    'Sensitive export review approval required'
)) {
    Assert-Contains $frontend $marker "frontend sensitive export review marker"
}

Assert-Contains $styles '.reporting-export-review-actions' "sensitive export review styling"

foreach ($marker in @(
    'POST /api/finance/reports/runs/:run_id/export-review',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject',
    'restricted finance report keys',
    'Large exports',
    'Cross-functional datasets',
    'External recipients',
    'finance_report_export_denied',
    'export_review_required'
)) {
    Assert-Contains $doc $marker "sensitive export review evidence"
}

foreach ($marker in @(
    'reporting_task_25_sensitive_export_review',
    'POST /api/finance/reports/runs/:run_id/export-review',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve',
    'POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject',
    'finance_report_export_review_requested',
    'finance_report_export_review_approved',
    'finance_report_export_review_rejected',
    'docs/reporting-sensitive-export-review.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 25 - Add Sensitive Export Review" "completed tracker task"

Write-Host "Reporting Task 25 sensitive export review contract passed."
