$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-seed-reference-data-policy.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $FrontendPath)) {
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
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredCategories = @(
    'shipper_types',
    'status_codes',
    'pickup_rule_codes',
    'access_rule_codes',
    'commodity_rule_codes',
    'document_requirement_codes',
    'review_reason_codes'
)

$RequiredValues = @(
    'customer_shipper',
    'third_party_shipper',
    'warehouse',
    'manufacturer',
    'active',
    'inactive',
    'blocked',
    'onboarding',
    'needs_review',
    'archived',
    'appointment_required',
    'first_come_first_served',
    'guard_shack',
    'dock_door_required',
    'temperature_controlled',
    'hazmat',
    'bol',
    'seal_certificate',
    'missing_required_setup',
    'duplicate_candidate',
    'risk_flag'
)

$RequiredFrontendTerms = @(
    'ShipperReferenceDataPolicy',
    'shipper_seed_reference_data_policies',
    'reference_category',
    'allowed_values',
    'production_source',
    'fixture_boundary',
    'demo_data_guard',
    'data_owner',
    'stable_error',
    'shipper_seed_reference_data_policy_contract_defines_allowed_values_ownership_and_demo_guards'
)

$RequiredDocTerms = @(
    'Shipper Seed And Reference Data Policy',
    'allowed shipper types',
    'status codes',
    'pickup rule codes',
    'access rule codes',
    'commodity rule codes',
    'document requirement codes',
    'review reason codes',
    'production reference data',
    'local test fixtures',
    'Prevent demo seed data',
    'reference data ownership',
    'shipper_reference_data_invalid_value',
    'shipper_reference_data_demo_seed_forbidden',
    'shipper_reference_data_owner_required',
    'scripts/shippers-seed-reference-data-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Shipper seed and reference data policy is documented in `docs/shippers-seed-reference-data-policy.md`',
    'scripts/shippers-seed-reference-data-policy-check.ps1',
    'ShipperReferenceDataPolicy',
    'shipper_seed_reference_data_policies',
    'allowed shipper types, status codes, pickup rule codes, access rule codes, commodity rule codes, document requirement codes, and review reason codes',
    'Separate production reference data from local test fixtures',
    'Prevent demo seed data from appearing in production',
    'Document reference data ownership',
    'Shippers seed and reference data policy contract passed.'
)

$FullShipperRoutes = @(
    'GET /api/shippers', 'POST /api/shippers', 'GET /api/shippers/export',
    'POST /api/shippers/import', 'POST /api/shippers/import/validate', 'GET /api/shippers/:id',
    'PATCH /api/shippers/:id', 'GET /api/shippers/:id/locations', 'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id', 'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences', 'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins', 'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history', 'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance', 'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups', 'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality', 'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block', 'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review', 'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete', 'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive', 'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates', 'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge', 'GET /api/shippers/:id/tasks', 'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules', 'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules', 'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules', 'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions', 'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules', 'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules', 'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements', 'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents', 'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults', 'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules', 'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts', 'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($Category in $RequiredCategories) {
    if ($Docs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper reference data docs category: $Category" }
    if ($RouteDocs.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper reference data category: $Category" }
    if ($Frontend.IndexOf($Category, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend shipper reference data category: $Category" }
}

foreach ($Value in $RequiredValues) {
    if ($Docs.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper reference data docs value: $Value" }
    if ($Frontend.IndexOf($Value, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend shipper reference data value: $Value" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper reference data frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper reference data docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes shipper reference data term: $Fragment" }
}

foreach ($Route in $FullShipperRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper reference data docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper reference data route: $Route" }
}

foreach ($Fragment in @(
    'docs/shippers-seed-reference-data-policy.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Define allowed shipper types, status codes, pickup rule codes, access rule codes, commodity rule codes, document requirement codes, and review reason codes',
    'Separate production reference data from local test fixtures',
    'Prevent demo seed data from appearing in production',
    'Document reference data ownership',
    'shipper_reference_data_invalid_value',
    'shipper_reference_data_demo_seed_forbidden',
    'shipper_reference_data_owner_required',
    'Shippers seed and reference data policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper reference data script term: $Fragment" }
}

if ($FullShipperRoutes.Count -ne 59) { $Missing += "shipper reference data full route count: $($FullShipperRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers seed and reference data policy contract passed.'
