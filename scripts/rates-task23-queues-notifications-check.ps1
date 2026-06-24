$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/queues", get(list_finance_rate_queues))',
    'route("/notifications", get(list_finance_rate_notifications))',
    'route("/bulk", post(bulk_finance_rate_action))',
    'route("/:rate_id/assign-owner", post(assign_finance_rate_owner))',
    'route("/:rate_id/watch", post(watch_finance_rate))',
    'FinanceRateQueueMutation',
    'finance_rate_operational_queue_context',
    'finance_rate_operational_notification_context',
    'rate_owner_workload_queue',
    'team_assignment',
    'reassignment',
    'watcher_subscriber_workflow',
    'renewal_calendar',
    'expiring_soon_alerts',
    'renewal_due_alerts',
    'bulk_renew',
    'bulk_expire',
    'bulk_replace',
    'bulk_owner_assignment',
    'wrong_rate_used_dispute',
    'closed_period_adjustment',
    'rollback_incorrect_approval',
    'audit_evidence',
    'permissions_preserved',
    'safe_disabled_reasons'
)

$routeMarkers = @(
    'Rates Task 23 operational queues and notifications route impact',
    'GET /api/finance/rates/queues',
    'POST /api/finance/rates/:rate_id/assign-owner',
    'POST /api/finance/rates/:rate_id/watch',
    'POST /api/finance/rates/bulk',
    'GET /api/finance/rates/notifications',
    'tenant scope',
    'audit evidence',
    'safe disabled reasons',
    'permission-restricted'
)

foreach ($marker in $backendMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 23 - Implement Operational Queues And Notifications*") {
    throw "Task 23 still present in rates.md"
}

Write-Host "Rates Task 23 queues and notifications check passed."
