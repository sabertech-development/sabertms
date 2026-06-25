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
$migration = "backend/migrations/0418_finance_report_shares.sql"
$doc = "docs/reporting-sharing-permissions.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/shares',
    '/shares/:share_id',
    'ReportShareRequest',
    'ReportShareRow',
    'list_finance_report_shares',
    'create_finance_report_share',
    'update_finance_report_share',
    'delete_finance_report_share',
    'validated_share_request',
    'authorize_share_resource',
    'report_share_json',
    'finance_report_shares_read',
    'finance_report_share_created',
    'finance_report_share_updated',
    'finance_report_share_revoked',
    'revoked_at is null',
    'where id = $1 and company_name = $2 and owner_user_id = $3'
)) {
    Assert-Contains $backend $marker "backend sharing marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/shares',
    'POST /api/finance/reports/shares',
    'PATCH /api/finance/reports/shares/:share_id',
    'DELETE /api/finance/reports/shares/:share_id',
    'finance_report_shares_read',
    'finance_report_share_created',
    'finance_report_share_updated',
    'finance_report_share_revoked',
    'finance_report_share_invalid',
    'finance_report_share_not_found'
)) {
    Assert-Contains $domain $marker "domain sharing contract"
}

foreach ($marker in @(
    '/api/finance/reports/shares',
    '/api/finance/reports/shares/{id}',
    '"target_scope":"team"',
    '"access_review_state":"approved"'
)) {
    Assert-Contains $smoke $marker "route smoke sharing"
}

foreach ($marker in @(
    'ReportingShare',
    'ReportingSharesResponse',
    'ReportingShareRequest',
    'reporting-shares-panel',
    'Sharing and permissions',
    'Share Run',
    'Approve Access',
    'create_reporting_share',
    'update_reporting_share',
    'delete_reporting_share',
    'reporting_shares_route',
    'reporting_share_route'
)) {
    Assert-Contains $frontend $marker "frontend sharing marker"
}

Assert-Contains $styles '.reporting-shares-panel' "sharing panel style"
Assert-Contains $styles '.reporting-share-save-row' "sharing save row style"

foreach ($marker in @(
    'finance_report_shares',
    'resource_kind',
    'target_scope',
    'permission_level',
    'access_review_state',
    'revoked_at'
)) {
    Assert-Contains $migration $marker "sharing migration marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/shares',
    'POST /api/finance/reports/shares',
    'PATCH /api/finance/reports/shares/:share_id',
    'DELETE /api/finance/reports/shares/:share_id',
    'cross-company access',
    'Revoked shares are excluded'
)) {
    Assert-Contains $doc $marker "sharing policy evidence"
}

foreach ($marker in @(
    'reporting_task_26_sharing_permissions',
    'GET /api/finance/reports/shares',
    'POST /api/finance/reports/shares',
    'PATCH /api/finance/reports/shares/:share_id',
    'DELETE /api/finance/reports/shares/:share_id',
    'backend/migrations/0418_finance_report_shares.sql',
    'docs/reporting-sharing-permissions.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-Contains "docs/migration-rollback-classification.md" "0418_finance_report_shares.sql" "rollback classification"
Assert-Contains "docs/migration-manifest.sha256" "0418_finance_report_shares.sql" "migration manifest"
Assert-NotContains $tracker "### Task 26 - Add Sharing And Permissions UX" "completed tracker task"

Write-Host "Reporting Task 26 sharing permissions contract passed."
