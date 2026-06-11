$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-data-retention-policy.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $BackendPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDomains = @(
    'profile',
    'contacts',
    'hours',
    'calendars',
    'appointment_rules',
    'access_rules',
    'geofence_events',
    'documents',
    'links',
    'notes',
    'audit'
)

$RequiredBackendTerms = @(
    'LocationDataRetentionPolicy',
    'location_data_retention_policies',
    'data_domain',
    'retention_period',
    'retention_trigger',
    'legal_hold_override',
    'purge_eligibility',
    'data_owner',
    'stable_error',
    'location_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility'
)

$RequiredDocTerms = @(
    'Locations Data Retention Policy',
    'Define retention periods for profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, links, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'retention classification',
    'legal hold overrides',
    'purge eligibility',
    'location_data_retention_legal_hold_active',
    'location_data_retention_purge_blocked',
    'location_data_retention_policy_required',
    'scripts/locations-data-retention-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Location data retention policy is documented in `docs/locations-data-retention-policy.md`',
    'scripts/locations-data-retention-policy-check.ps1',
    'LocationDataRetentionPolicy',
    'location_data_retention_policies',
    'profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, links, notes, and audit',
    'Define retention periods for profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, links, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'location_data_retention_legal_hold_active',
    'location_data_retention_purge_blocked',
    'location_data_retention_policy_required',
    'Locations data retention policy contract passed.'
)

$FullLocationRoutes = @(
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

foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "location retention docs domain: $Domain" }
    if ($RouteDocs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location retention domain: $Domain" }
    if ($Backend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location retention domain: $Domain" }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location retention backend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location retention docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location retention term: $Fragment" }
}

foreach ($Route in $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location retention docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location retention route: $Route" }
}

foreach ($Fragment in @(
    'docs/locations-data-retention-policy.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Define retention periods for profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, links, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'location_data_retention_legal_hold_active',
    'location_data_retention_purge_blocked',
    'location_data_retention_policy_required',
    'Locations data retention policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location retention script term: $Fragment" }
}

if ($FullLocationRoutes.Count -ne 51) { $Missing += "location retention full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations data retention policy contract passed.'
