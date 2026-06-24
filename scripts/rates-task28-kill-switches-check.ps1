$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/kill-switches", get(list_finance_rate_kill_switches))',
    '"/kill-switches/:switch_id"',
    'FINANCE_RATES_KILL_SWITCH',
    'FinanceRateKillSwitchMutation',
    'async fn list_finance_rate_kill_switches',
    'async fn update_finance_rate_kill_switch',
    'finance_rate_kill_switch_context',
    'rate_creation',
    'rate_updates',
    'rate_approvals',
    'rate_imports',
    'rate_exports',
    'rate_lookup_matching',
    'rate_explain',
    'rate_books',
    'portal_visibility',
    'external_api_consumers',
    'event_replay',
    'bulk_actions',
    'support_diagnostics',
    'operator_safe_disabled_explanation',
    'disabled_state',
    'fail_closed',
    'no_hidden_partial_writes',
    'no_untracked_state_drift'
)

$routeMarkers = @(
    'Rates Task 28 release kill switches route impact',
    'GET /api/finance/rates/kill-switches',
    'PATCH /api/finance/rates/kill-switches/:switch_id',
    'finance.rates.kill_switch',
    'disabled_state=fail_closed',
    'no_hidden_partial_writes=true',
    'no_untracked_state_drift=true'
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

if ($tasks -like "*Task 28 - Implement Release Kill Switches*") {
    throw "Task 28 still present in rates.md"
}

Write-Host "Rates Task 28 kill switches check passed."
