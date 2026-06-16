$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-notification-rules.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_notification_missing_geocode',
    'location_notification_invalid_hours',
    'location_notification_appointment_rule_missing',
    'location_notification_geofence_failure',
    'location_notification_blocked_status',
    'location_notification_detention_spike',
    'location_notification_missed_appointment_spike',
    'location_notification_needs_review_state',
    'location_notification_owner_routing',
    'location_notification_duplicate_suppression',
    'location_notification_generation_audit'
)

$StableErrors = @(
    'location_notification_missing_geocode_unavailable',
    'location_notification_invalid_hours_unavailable',
    'location_notification_appointment_rule_missing',
    'location_notification_geofence_failure_unavailable',
    'location_notification_blocked_status_unavailable',
    'location_notification_detention_spike_unavailable',
    'location_notification_missed_appointment_spike_unavailable',
    'location_notification_needs_review_unavailable',
    'location_notification_owner_route_required',
    'location_notification_duplicate_suppression_failed',
    'location_notification_generation_audit_required'
)

$SourceTerms = @(
    'LocationNotificationRulePolicy',
    'LocationNotificationRule',
    'location_notification_rule_policies',
    'location_notification_supported_trigger',
    'location_notification_valid_owner_route',
    'location_notification_suppresses_duplicate_active',
    'location_notification_generation_audited',
    'location_notification_rule_rows',
    'missing_geocode',
    'invalid_hours',
    'appointment_rule_missing',
    'geofence_failure',
    'blocked_status',
    'detention_spike',
    'missed_appointment_spike',
    'needs_review_state',
    'route_owner',
    'customer_operations_route',
    'carrier_operations_route',
    'dispatcher_route',
    'duplicate_active_count',
    'notification_generation_audit',
    'location_notification_rules_contract_routes_suppresses_duplicates_and_audits'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Notification Rules',
    'Support notifications for missing geocode, invalid hours, appointment rule missing, geofence failure, blocked status, detention spike, missed appointment spike, and needs-review state',
    'Route notifications by owner, customer operations, carrier operations, or dispatcher',
    'Suppress duplicate active notifications',
    'Audit notification generation',
    'scripts/locations-notification-rules-check.ps1',
    'Locations notification rules contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location notification rules is documented in `docs/locations-notification-rules.md`',
    'scripts/locations-notification-rules-check.ps1',
    'LocationNotificationRulePolicy',
    'LocationNotificationRule',
    'location_notification_rule_policies',
    'location_notification_supported_trigger',
    'location_notification_valid_owner_route',
    'location_notification_suppresses_duplicate_active',
    'location_notification_generation_audited',
    'location_notification_rule_rows',
    'Support notifications for missing geocode, invalid hours, appointment rule missing, geofence failure, blocked status, detention spike, missed appointment spike, and needs-review state',
    'Route notifications by owner, customer operations, carrier operations, or dispatcher',
    'Suppress duplicate active notifications',
    'Audit notification generation',
    'Locations notification rules contract passed.'
) + $Controls + $StableErrors

$LocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location notification source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location notification documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location notification route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location notification rules is documented[\s\S]*?This location notification rules pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location notification rules route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location notification route inventory entry: $Route"
    }
}

Write-Output "Locations notification rules contract passed; route_count=$($LocationRoutes.Count)"
