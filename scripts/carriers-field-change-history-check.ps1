$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-field-change-history.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'
$BackendPath = Join-Path $Root 'backend/src/api/carriers.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $FrontendPath, $BackendPath)) {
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
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredFields = @(
    'field_name',
    'previous_value',
    'new_value',
    'actor',
    'timestamp',
    'route',
    'reason',
    'value_redacted',
    'correlation_id',
    'idempotency_key'
)

$RequiredSensitiveFields = @(
    'tax_id',
    'banking_profile',
    'remittance_address',
    'risk_notes',
    'claims_status',
    'linehaul_rate',
    'accessorial_terms'
)

$RequiredBackendTerms = @(
    'carrier_update_audit_event',
    'carrier_contact_update_audit_event',
    'carrier_compliance_update_audit_event',
    'carrier_insurance_verification_audit_event',
    'carrier_authority_verification_audit_event',
    'carrier_lane_update_audit_event',
    'carrier_packet_update_audit_event',
    'carrier_claims_incidents_audit_event',
    'write_carrier_rates_audit',
    'carrier_rate_agreements_audit_snapshot',
    'changed_fields',
    'changes',
    '"before"',
    '"after"',
    'actor_email',
    'audit_timestamp_utc',
    'route',
    'reason',
    'correlation_id',
    'idempotency_key'
)

$RequiredFrontendTerms = @(
    'CarrierFieldChangeHistoryRecord',
    'field_change_history: Vec<CarrierFieldChangeHistoryRecord>',
    'title: "Change History"',
    'carrier_field_change_history_rows',
    'carrier_change_history_value',
    'Restricted',
    'value_redacted',
    'previous_value',
    'new_value',
    'carrier_field_change_history_contract_stores_route_actor_reason_and_redacts_values'
)

$RequiredDocTerms = @(
    'Carrier Field Change History',
    'field-level carrier change history',
    'previous value',
    'new value',
    'actor',
    'timestamp',
    'route',
    'reason',
    'value_redacted',
    'Change History',
    'carrier_change_history_query_failed',
    'scripts/carriers-field-change-history-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier field-level change history is documented in `docs/carriers-field-change-history.md`',
    'scripts/carriers-field-change-history-check.ps1',
    'CarrierFieldChangeHistoryRecord',
    'field_change_history',
    'Store previous value, new value, actor, timestamp, route, and reason',
    'Redact sensitive previous and new values',
    'Show change history in the carrier inspector',
    'carrier_change_history_query_failed'
)

$RequiredRoutes = @(
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    'GET /api/carriers',
    'GET /api/carriers/export',
    'POST /api/carriers',
    'POST /api/carriers/import',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents',
    'POST /api/carriers/:id/documents',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes',
    'POST /api/carriers/:id/lanes',
    'PATCH /api/carriers/:id/lanes/:lane_id',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/packet',
    'PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history',
    'GET /api/carriers/:id/tender-history',
    'GET /api/carriers/:id/communication-history',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents',
    'PUT /api/carriers/:id/claims-incidents'
)

foreach ($Fragment in $RequiredFields) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history docs field: $Fragment"
    }
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history frontend field: $Fragment"
    }
}

foreach ($Fragment in $RequiredSensitiveFields) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history sensitive docs field: $Fragment"
    }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history backend term: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history frontend term: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history docs term: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes carrier field change history term: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier field change history docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes carrier field change history route: $Route"
    }
}

foreach ($Fragment in @(
    'docs/carriers-field-change-history.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'backend/src/api/carriers.rs',
    'Carriers field change history contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier field change history script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers field change history contract passed.'
