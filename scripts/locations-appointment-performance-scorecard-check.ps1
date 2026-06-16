$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-appointment-performance-scorecard.md'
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
    'location_appointment_performance_kept_rate',
    'location_appointment_performance_exception_counts',
    'location_appointment_performance_average_wait',
    'location_appointment_performance_location_scorecard',
    'location_appointment_performance_task_link',
    'location_appointment_performance_calculation_tests'
)

$StableErrors = @(
    'location_appointment_performance_kept_rate_unavailable',
    'location_appointment_performance_counts_unavailable',
    'location_appointment_performance_wait_unavailable',
    'location_appointment_performance_scorecard_unavailable',
    'location_appointment_performance_task_link_required',
    'location_appointment_performance_calculation_failed'
)

$SourceTerms = @(
    'LocationAppointmentPerformanceScorecardPolicy',
    'LocationAppointmentPerformanceScorecard',
    'location_appointment_performance_scorecard_policies',
    'location_appointment_performance_kept_rate',
    'location_appointment_performance_average_wait_minutes',
    'location_appointment_performance_links_to_tasks',
    'location_appointment_performance_scorecard_rows',
    'appointment_kept_count',
    'appointment_total_count',
    'missed_appointments',
    'reschedules',
    'late_arrivals',
    'early_arrivals',
    'no_shows',
    'total_wait_minutes',
    'wait_sample_count',
    'task_link',
    'location_appointment_performance_scorecard_contract_tracks_rates_tasks_and_calculations'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Appointment Performance Scorecard',
    'Track appointment kept rate, missed appointments, reschedules, late arrivals, early arrivals, no-shows, and average wait time',
    'Show scorecard by location',
    'Link poor performance to Tasks',
    'Add tests for scorecard calculations',
    'scripts/locations-appointment-performance-scorecard-check.ps1',
    'Locations appointment performance scorecard contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location appointment performance scorecard is documented in `docs/locations-appointment-performance-scorecard.md`',
    'scripts/locations-appointment-performance-scorecard-check.ps1',
    'LocationAppointmentPerformanceScorecardPolicy',
    'LocationAppointmentPerformanceScorecard',
    'location_appointment_performance_scorecard_policies',
    'location_appointment_performance_kept_rate',
    'location_appointment_performance_average_wait_minutes',
    'location_appointment_performance_links_to_tasks',
    'location_appointment_performance_scorecard_rows',
    'Track appointment kept rate, missed appointments, reschedules, late arrivals, early arrivals, no-shows, and average wait time',
    'Show scorecard by location',
    'Link poor performance to Tasks',
    'Add tests for scorecard calculations',
    'Locations appointment performance scorecard contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location appointment performance source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location appointment performance documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location appointment performance route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location appointment performance scorecard is documented[\s\S]*?This appointment performance scorecard pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location appointment performance scorecard route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location appointment performance route inventory entry: $Route"
    }
}

Write-Output "Locations appointment performance scorecard contract passed; route_count=$($LocationRoutes.Count)"
