$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-canonical-status-type-glossary.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredEntries = @(
    'status_onboarding',
    'status_active',
    'status_inactive',
    'status_blocked',
    'status_needs_review',
    'status_archived',
    'type_standard',
    'type_warehouse',
    'type_manufacturer',
    'pickup_rule_appointment_required',
    'access_rule_guard_shack',
    'document_requirement_bol',
    'commodity_rule_temperature_controlled',
    'review_state_pending',
    'risk_state_high'
)

$RequiredTerms = @(
    'glossary_key',
    'machine_code',
    'operator_label',
    'category',
    'allowed_transition',
    'Define every machine status, machine type, and operator-facing label',
    'Include lifecycle, pickup rule, access, document, commodity, review, and risk states',
    'Document allowed transitions where applicable',
    'Add tests for label mapping',
    'shipper_canonical_glossary_unknown_code',
    'shipper_canonical_glossary_label_required',
    'shipper_canonical_glossary_transition_required',
    'shipper_canonical_glossary_update'
)

$RequiredRouteDocTerms = @(
    'Shipper canonical status and type glossary is documented in `docs/shippers-canonical-status-type-glossary.md`',
    'scripts/shippers-canonical-status-type-glossary-check.ps1',
    'ShipperCanonicalStatusTypeGlossaryEntry',
    'shipper_canonical_status_type_glossary_entries',
    'machine status, machine type, operator-facing label, lifecycle, pickup rule, access, document, commodity, review, risk state, and allowed transition',
    'Define every machine status, machine type, and operator-facing label',
    'Include lifecycle, pickup rule, access, document, commodity, review, and risk states',
    'Document allowed transitions where applicable',
    'Add tests for label mapping',
    'Shippers canonical status and type glossary contract passed.'
)

$RequiredFrontendTerms = @(
    'ShipperCanonicalStatusTypeGlossaryEntry',
    'shipper_canonical_status_type_glossary_entries',
    'glossary_key',
    'machine_code',
    'operator_label',
    'category',
    'allowed_transition',
    'shipper_canonical_status_type_glossary_contract_maps_labels_and_transitions'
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

$RequiredScriptTerms = @(
    'docs/shippers-canonical-status-type-glossary.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Shippers canonical status and type glossary contract passed.'
)

$Missing = @()
foreach ($Entry in $RequiredEntries) {
    if ($Docs.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper canonical glossary docs entry: $Entry" }
    if ($RouteDocs.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes canonical glossary entry: $Entry" }
    if ($Frontend.IndexOf($Entry, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend canonical glossary entry: $Entry" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper canonical glossary docs term: $Fragment" }
}
foreach ($Route in $FullShipperRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper canonical glossary docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes canonical glossary route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes canonical glossary term: $Fragment" }
}
foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "frontend canonical glossary term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper canonical glossary script term: $Fragment" }
}
if ($FullShipperRoutes.Count -ne 59) { $Missing += "shipper canonical glossary full route count: $($FullShipperRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers canonical status and type glossary contract passed.'
