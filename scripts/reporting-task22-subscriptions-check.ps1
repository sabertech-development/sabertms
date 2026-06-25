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
$migration = "backend/migrations/0417_finance_report_subscriptions.sql"
$alertDoc = "docs/reporting-alert-definitions.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    "/subscriptions",
    "/subscriptions/:subscription_id",
    "list_finance_report_subscriptions",
    "create_finance_report_subscription",
    "update_finance_report_subscription",
    "delete_finance_report_subscription",
    'where id = $1 and company_name = $2 and owner_user_id = $3',
    "finance_report_subscriptions_read",
    "finance_report_subscription_created",
    "finance_report_subscription_updated",
    "finance_report_subscription_deleted",
    "finance_report_subscription_invalid",
    "finance_report_subscription_unavailable"
)) {
    Assert-Contains $backend $marker "backend subscription marker"
}

foreach ($marker in @(
    "GET /api/finance/reports/subscriptions",
    "POST /api/finance/reports/subscriptions",
    "PATCH /api/finance/reports/subscriptions/:subscription_id",
    "DELETE /api/finance/reports/subscriptions/:subscription_id",
    "finance_report_subscription_invalid",
    "finance_report_subscription_conflict",
    "finance_report_subscription_not_found",
    "finance_report_subscription_unavailable"
)) {
    Assert-Contains $domain $marker "domain subscription contract"
}

foreach ($marker in @(
    "/api/finance/reports/subscriptions",
    "/api/finance/reports/subscriptions/{id}",
    '"event_type":"failed"',
    '"enabled":false'
)) {
    Assert-Contains $smoke $marker "route smoke inventory"
}

foreach ($marker in @(
    "ReportingSubscription",
    "reporting-subscriptions-panel",
    "Report subscriptions and alerts",
    "Save Subscription",
    "save_reporting_subscription",
    "toggle_reporting_subscription",
    "delete_reporting_subscription",
    "reporting_subscriptions_route",
    "reporting_subscription_route",
    "finance_report_subscription_invalid"
)) {
    Assert-Contains $frontend $marker "frontend subscription marker"
}

Assert-Contains $styles ".reporting-subscriptions-panel" "subscription panel style"
Assert-Contains $styles ".reporting-subscription-save-row" "subscription save row style"

foreach ($marker in @(
    "finance_report_subscriptions",
    "report_ready",
    "threshold_exceeded",
    "export_expiring",
    "target_scope"
)) {
    Assert-Contains $migration $marker "migration subscription marker"
}

foreach ($marker in @(
    "threshold_exceeded",
    "anomaly",
    "export_expiring",
    'user`, `team`, and `role',
    "DELETE /api/finance/reports/subscriptions/:subscription_id"
)) {
    Assert-Contains $alertDoc $marker "alert definition evidence"
}

foreach ($marker in @(
    "reporting_task_22_subscriptions_alerts",
    "GET /api/finance/reports/subscriptions",
    "POST /api/finance/reports/subscriptions",
    "PATCH /api/finance/reports/subscriptions/:subscription_id",
    "DELETE /api/finance/reports/subscriptions/:subscription_id",
    "docs/reporting-alert-definitions.md",
    "backend/migrations/0417_finance_report_subscriptions.sql"
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-Contains "docs/migration-rollback-classification.md" "0417_finance_report_subscriptions.sql" "rollback classification"
Assert-Contains "docs/migration-manifest.sha256" "0417_finance_report_subscriptions.sql" "migration manifest"
Assert-NotContains $tracker "### Task 22 - Add Subscriptions And Alerts" "completed tracker task"

Write-Host "Reporting Task 22 subscriptions contract passed."
