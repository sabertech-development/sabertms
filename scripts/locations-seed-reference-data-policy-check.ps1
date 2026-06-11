$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-seed-reference-data-policy.md'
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

$RequiredCategories = @(
    'location_types',
    'status_codes',
    'access_rule_codes',
    'appointment_method_codes',
    'risk_codes',
    'review_reason_codes',
    'geofence_codes',
    'import_export_codes'
)

$RequiredValues = @(
    'shipper',
    'receiver',
    'yard',
    'terminal',
    'port',
    'rail_ramp',
    'warehouse',
    'cross_dock',
    'shop',
    'customer_facility',
    'carrier_facility',
    'active',
    'inactive',
    'blocked',
    'needs_review',
    'archived',
    'geocode_review',
    'restored',
    'driver_check_in',
    'credentialed_gate',
    'yard_check_in',
    'terminal_check_in',
    'shop_check_in',
    'customer_access',
    'carrier_access',
    'manual_access',
    'appointment_required',
    'appointment_optional',
    'appointment_portal',
    'phone',
    'email',
    'api',
    'fcfs',
    'manual',
    'low',
    'medium',
    'high',
    'critical',
    'missing_geocode',
    'missing_hours',
    'duplicate_candidate',
    'restricted_instruction',
    'data_quality',
    'duplicate_review',
    'blocked_review',
    'archive_restore',
    'customer_link_review',
    'carrier_link_review',
    'compliance_review'
)

$RequiredBackendTerms = @(
    'LocationReferenceDataPolicy',
    'location_seed_reference_data_policies',
    'reference_category',
    'allowed_values',
    'production_source',
    'fixture_boundary',
    'demo_data_guard',
    'data_owner',
    'stable_error',
    'location_seed_reference_data_policy_contract_defines_allowed_values_ownership_and_demo_guards'
)

$RequiredDocTerms = @(
    'Locations Seed And Reference Data Policy',
    'allowed location types',
    'status codes',
    'access rule codes',
    'appointment method codes',
    'risk codes',
    'review reason codes',
    'production reference data',
    'local test fixtures',
    'Prevent demo seed data',
    'reference data ownership',
    'location_reference_data_invalid_value',
    'location_reference_data_demo_seed_forbidden',
    'location_reference_data_owner_required',
    'location_reference_data_fixture_scope_required',
    'scripts/locations-seed-reference-data-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Location seed and reference data policy is documented in `docs/locations-seed-reference-data-policy.md`',
    'scripts/locations-seed-reference-data-policy-check.ps1',
    'LocationReferenceDataPolicy',
    'location_seed_reference_data_policies',
    'allowed location types, status codes, access rule codes, appointment method codes, risk codes, and review reason codes',
    'Separate production reference data from local test fixtures',
    'Prevent demo seed data from appearing in production',
    'Document reference data ownership',
    'Locations seed and reference data policy contract passed.'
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

foreach ($Category in $RequiredCategories) {
    if ($Docs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "location reference data docs category: $Category" }
    if ($RouteDocs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location reference data category: $Category" }
    if ($Backend.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location reference data category: $Category" }
}

foreach ($Value in $RequiredValues) {
    if ($Docs.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) { $Missing += "location reference data docs value: $Value" }
    if ($Backend.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location reference data value: $Value" }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location reference data backend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location reference data docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location reference data term: $Fragment" }
}

foreach ($Route in $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location reference data docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location reference data route: $Route" }
}

foreach ($Fragment in @(
    'docs/locations-seed-reference-data-policy.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Define allowed location types, status codes, access rule codes, appointment method codes, risk codes, and review reason codes',
    'Separate production reference data from local test fixtures',
    'Prevent demo seed data from appearing in production',
    'Document reference data ownership',
    'location_reference_data_invalid_value',
    'location_reference_data_demo_seed_forbidden',
    'location_reference_data_owner_required',
    'location_reference_data_fixture_scope_required',
    'Locations seed and reference data policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location reference data script term: $Fragment" }
}

if ($FullLocationRoutes.Count -ne 51) { $Missing += "location reference data full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations seed and reference data policy contract passed.'
