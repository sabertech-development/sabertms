$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-field-change-history.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRules = @(
    'legal_name_history',
    'status_history',
    'owner_history',
    'linked_customer_history',
    'pickup_location_history',
    'pickup_rule_history',
    'access_rule_history',
    'document_requirement_history',
    'load_default_history',
    'restricted_instruction_history'
)

$RequiredTerms = @(
    'previous value',
    'new value',
    'actor',
    'timestamp',
    'route',
    'reason',
    'redaction policy',
    'inspector section',
    'Store previous value, new value, actor, timestamp, route, and reason for key shipper fields',
    'Redact sensitive previous and new values when permission is missing',
    'Show change history in the shipper inspector',
    'Add tests for change history redaction',
    'shipper_field_change_history_redacted',
    'shipper_field_change_history_permission_required',
    'shipper_field_change_history_audit_required',
    'shipper_field_change_history_update'
)

$RequiredRouteDocTerms = @(
    'Shipper field change history is documented in `docs/shippers-field-change-history.md`',
    'scripts/shippers-field-change-history-check.ps1',
    'shipper_field_change_history_fields',
    'previous value, new value, actor, timestamp, route, reason, redaction policy, and inspector change history',
    'Store previous value, new value, actor, timestamp, route, and reason for key shipper fields',
    'Redact sensitive previous and new values when permission is missing',
    'Show change history in the shipper inspector',
    'Add tests for change history redaction',
    'Shippers field change history contract passed.'
)

$RequiredFrontendTerms = @(
    'ShipperFieldChangeHistoryField',
    'shipper_field_change_history_fields',
    'history_key',
    'field_name',
    'previous_value',
    'new_value',
    'actor',
    'changed_at',
    'route',
    'reason',
    'redaction_policy',
    'inspector_section',
    'shipper_field_change_history_contract_records_redacts_and_surfaces_inspector_history'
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
    'docs/shippers-field-change-history.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Shippers field change history contract passed.'
)

$Missing = @()
foreach ($Rule in $RequiredRules) {
    if ($Docs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper field change history docs rule: $Rule" }
    if ($RouteDocs.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes field change history rule: $Rule" }
    if ($Frontend.IndexOf($Rule, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend field change history rule: $Rule" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper field change history docs term: $Fragment" }
}
foreach ($Route in $FullShipperRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper field change history docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes field change history route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes field change history term: $Fragment" }
}
foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "frontend field change history term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper field change history script term: $Fragment" }
}
if ($FullShipperRoutes.Count -ne 59) { $Missing += "shipper field change history full route count: $($FullShipperRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers field change history contract passed.'
