$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/events", get(list_finance_rate_events))',
    'route("/events/replay", post(replay_finance_rate_events))',
    'route("/events/:event_id", get(get_finance_rate_event))',
    'FINANCE_RATES_EVENT_REPLAY',
    'FinanceRateEventReplayRequest',
    'async fn list_finance_rate_events',
    'async fn get_finance_rate_event',
    'async fn replay_finance_rate_events',
    'finance_rate_event_outbox_context',
    'idempotent_delivery',
    'retry_policy',
    'dead_letter_behavior',
    'replay_behavior',
    'backfill_behavior',
    'consumer_redaction_policy',
    'external_event_consumers_cannot_mutate_rates',
    'external_mutation_allowed'
)

$eventMarkers = @(
    'rate_created',
    'rate_updated',
    'rate_submitted',
    'rate_approved',
    'rate_rejected',
    'rate_expired',
    'rate_reactivated',
    'rate_archived',
    'rate_restored',
    'rate_superseded',
    'rate_renewed',
    'rate_imported',
    'rate_exported',
    'rate_legal_held',
    'rate_hold_released',
    'rate_looked_up',
    'rate_matched',
    'rate_no_matched',
    'rate_conflict_detected'
)

$frontendMarkers = @(
    'Notification event contracts',
    'Audit event retention',
    'Separate audit events'
)

$routeMarkers = @(
    'Rates Task 22 event webhook and outbox route impact',
    'GET /api/finance/rates/events',
    'GET /api/finance/rates/events/:event_id',
    'POST /api/finance/rates/events/replay',
    'finance.rates.event_replay',
    'idempotent delivery',
    'dead-letter behavior',
    'External event consumers cannot mutate rates',
    'external_mutation_allowed=false'
)

foreach ($marker in $backendMarkers + $eventMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $frontendMarkers) {
    if ($frontend -notlike "*$marker*") {
        throw "Missing frontend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 22 - Implement Event, Webhook, And Outbox Model*") {
    throw "Task 22 still present in rates.md"
}

Write-Host "Rates Task 22 events and outbox check passed."
