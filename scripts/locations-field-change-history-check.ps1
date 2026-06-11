$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-field-change-history.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'previous value',
    'new value',
    'actor',
    'timestamp',
    'route',
    'reason',
    'Redact sensitive previous and new values',
    'Show change history in the location inspector',
    'value_redacted',
    'Restricted',
    'Empty',
    'location_change_history_query_failed'
)

$RequiredRouteDocTerms = @(
    'Location field-level change history is documented in `docs/locations-field-change-history.md`',
    'scripts/locations-field-change-history-check.ps1',
    'LocationFieldChangeHistoryRecord',
    'field_change_history',
    'Show change history in the location inspector',
    'Redact sensitive previous and new values',
    'location_change_history_query_failed'
)

$RequiredBackendTerms = @(
    'LocationFieldChangeHistoryRecord',
    'field_change_history: Vec<LocationFieldChangeHistoryRecord>',
    'fetch_location_field_change_history',
    'redact_location_field_change_history',
    'location_change_history_field_sensitive',
    'location_change_history_field_visible',
    'search_audit_log',
    'filters->''changes''',
    'location_field_change_history_contract_stores_route_actor_reason_and_redacts_values',
    'location_field_change_history_redacts_sensitive_previous_and_new_values'
)

$RequiredFrontendTerms = @(
    'LocationFieldChangeHistoryRecord',
    'field_change_history: Vec<LocationFieldChangeHistoryRecord>',
    'title: "Change History"',
    'location_field_change_history_rows',
    'location_change_history_value',
    'No field-level location change history',
    'location_field_change_history_contract_renders_redacted_history_in_inspector'
)

$RequiredRoutes = @(
    '/locations',
    '/locations/:location_id',
    '/locations?selected_id={location_id}',
    'GET /api/locations?q={query}&limit={limit}',
    'POST /api/locations',
    'GET /api/locations/export',
    'POST /api/locations/import',
    'POST /api/locations/import/validate',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block',
    'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore',
    'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive',
    'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore',
    'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks',
    'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review',
    'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers',
    'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history',
    'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents',
    'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions',
    'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts',
    'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id',
    'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours',
    'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar',
    'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$Missing = @()
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location field change history docs term: $Fragment" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location field change history term: $Fragment" }
}
foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend location field change history term: $Fragment" }
}
foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "frontend location field change history term: $Fragment" }
}
foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location field change history docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location field change history route: $Route" }
}
foreach ($Fragment in @('docs/locations-field-change-history.md', 'apiroutes.md', 'backend/src/api/locations.rs', 'frontend/src/pages/locations.rs', 'Locations field change history contract passed.')) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location field change history script term: $Fragment" }
}
if ($RequiredRoutes.Count -ne 54) { $Missing += "location field change history route count: $($RequiredRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations field change history contract passed.'
