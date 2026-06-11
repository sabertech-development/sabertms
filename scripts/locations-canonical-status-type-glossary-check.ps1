$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-canonical-status-type-glossary.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredEntries = @(
    'status_active',
    'status_inactive',
    'status_blocked',
    'status_needs_review',
    'status_archived',
    'status_geocode_review',
    'status_restored',
    'type_shipper',
    'type_receiver',
    'type_yard',
    'type_terminal',
    'type_port',
    'type_rail_ramp',
    'type_warehouse',
    'type_cross_dock',
    'type_shop',
    'type_customer_facility',
    'type_carrier_facility',
    'type_other',
    'geocode_missing',
    'geocode_low_confidence',
    'geocode_verified',
    'appointment_required',
    'appointment_optional',
    'appointment_portal',
    'access_driver_check_in',
    'access_credentialed_gate',
    'access_yard_check_in',
    'access_manual',
    'geofence_enabled',
    'geofence_disabled',
    'geofence_missing',
    'geofence_override',
    'risk_low',
    'risk_medium',
    'risk_high',
    'risk_critical',
    'review_open',
    'review_completed',
    'review_overdue'
)

$RequiredTerms = @(
    'glossary_key',
    'machine_code',
    'operator_label',
    'category',
    'allowed_transition',
    'Define every machine status, machine type, and operator-facing label',
    'Include lifecycle, geocode, appointment, access, geofence, risk, and review states',
    'Document allowed transitions where applicable',
    'Add tests for label mapping',
    'invalid_location_status',
    'invalid_location_type',
    'location_status_reason_required',
    'location_canonical_glossary_update',
    'Locations canonical status and type glossary contract passed.'
)

$RequiredRouteDocTerms = @(
    'Location canonical status and type glossary is documented in `docs/locations-canonical-status-type-glossary.md`',
    'scripts/locations-canonical-status-type-glossary-check.ps1',
    'LocationCanonicalStatusTypeGlossaryEntry',
    'location_canonical_status_type_glossary_entries',
    'machine status, machine type, operator-facing label, lifecycle, geocode, appointment, access, geofence, risk, review state, and allowed transition',
    'Define every machine status, machine type, and operator-facing label',
    'Include lifecycle, geocode, appointment, access, geofence, risk, and review states',
    'Document allowed transitions where applicable',
    'Add tests for label mapping',
    'Locations canonical status and type glossary contract passed.'
)

$RequiredBackendTerms = @(
    'LocationCanonicalStatusTypeGlossaryEntry',
    'location_canonical_status_type_glossary_entries',
    'location_canonical_status_type_label',
    'glossary_key',
    'machine_code',
    'operator_label',
    'category',
    'allowed_transition',
    'location_canonical_status_type_glossary_contract_maps_labels_and_transitions'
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
foreach ($Entry in $RequiredEntries) {
    if ($Docs.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "location canonical glossary docs entry: $Entry" }
    if ($RouteDocs.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location canonical glossary entry: $Entry" }
    if ($Backend.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location canonical glossary entry: $Entry" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location canonical glossary docs term: $Fragment" }
}
foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location canonical glossary docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location canonical glossary route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location canonical glossary term: $Fragment" }
}
foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend location canonical glossary term: $Fragment" }
}
foreach ($Fragment in @('docs/locations-canonical-status-type-glossary.md', 'apiroutes.md', 'backend/src/api/locations.rs', 'Locations canonical status and type glossary contract passed.')) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location canonical glossary script term: $Fragment" }
}
if ($RequiredRoutes.Count -ne 54) { $Missing += "location canonical glossary route count: $($RequiredRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations canonical status and type glossary contract passed.'
