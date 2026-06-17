$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-legal-hold.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteGuidePath = Join-Path $Root 'docs/assets-route-documentation.md'
$CriteriaPath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0401_asset_legal_holds.sql'

$Files = @(
    $DocsPath,
    $RoutesPath,
    $RouteGuidePath,
    $CriteriaPath,
    $BackendPath,
    $FrontendPath,
    $MigrationPath
)

$Missing = @()
foreach ($Path in $Files) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteGuide = Get-Content -Raw -LiteralPath $RouteGuidePath
$Criteria = Get-Content -Raw -LiteralPath $CriteriaPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$WorkflowSteps = @(
    'legal_hold_read_state',
    'legal_hold_place',
    'legal_hold_active_blockers',
    'legal_hold_release_approval',
    'legal_hold_audit'
)

$RequiredTerms = @(
    'Asset legal hold is documented in `docs/assets-legal-hold.md`',
    'scripts/assets-legal-hold-check.ps1',
    'backend/migrations/0401_asset_legal_holds.sql',
    'asset_legal_holds',
    'AssetLegalHoldRecord',
    'AssetLegalHoldView',
    'AssetLegalHoldMutationRequest',
    'NormalizedAssetLegalHold',
    'validate_asset_legal_hold_request',
    'asset_legal_hold_view',
    'asset_legal_hold_blocks_route',
    'ASSET_LEGAL_HOLD_BLOCKED_MUTATION_ROUTES',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'GET /api/assets/:id/legal-hold',
    'PUT /api/assets/:id/legal-hold',
    'Legal Hold',
    'asset_legal_hold_query_failed',
    'asset_legal_hold_update_reason_required',
    'asset_legal_hold_state_required',
    'asset_legal_hold_state_invalid',
    'asset_legal_hold_reason_required',
    'asset_legal_hold_owner_required',
    'asset_legal_hold_effective_at_required',
    'asset_legal_hold_release_approval_required',
    'asset_legal_hold_release_approver_required',
    'asset_legal_hold_release_approved_at_required',
    'asset_legal_hold_release_reason_required',
    'asset_legal_hold_update_failed',
    'asset_legal_hold_audit_failed',
    'asset_legal_hold_placed',
    'asset_legal_hold_released',
    'asset_legal_hold_updated',
    'asset_legal_hold_blocked_destructive_edit',
    'asset_legal_hold_active_destructive_edit_blocked',
    'asset_legal_hold_contract_supports_release_approval_blocks_destructive_routes_and_audits',
    'Assets legal hold contract passed.'
) + $WorkflowSteps

$FullAssetRoutes = @(
    '/assets',
    '/assets?selected_id={asset_id}',
    '/assets?mode=create',
    '/assets?mode=import',
    '/assets?{filters}',
    '/assets/:asset_id/assignments',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/compliance',
    '/assets/:asset_id/documents',
    '/assets/:asset_id/tracking-provider',
    '/assets/:asset_id/telematics',
    '/assets/:asset_id/location-history',
    '/assets/:asset_id/audit',
    '/assets/:asset_id/setup-completeness',
    '/tracking?asset={unit_number}',
    '/loads?asset={unit_number}',
    'GET /api/auth/session',
    'GET /api/assets',
    'GET /api/assets/export',
    'POST /api/assets',
    'POST /api/assets/import/validate',
    'POST /api/assets/import',
    'GET /api/assets/inspection-templates',
    'POST /api/assets/inspection-templates',
    'PATCH /api/assets/inspection-templates/:template_id',
    'GET /api/assets/:id',
    'GET /api/assets/:id/events',
    'PATCH /api/assets/:id',
    'GET /api/assets/:id/hierarchy',
    'PUT /api/assets/:id/hierarchy',
    'GET /api/assets/:id/yard',
    'PUT /api/assets/:id/yard',
    'GET /api/assets/:id/reservations',
    'POST /api/assets/:id/reservations',
    'PATCH /api/assets/:id/reservations/:reservation_id',
    'GET /api/assets/:id/compatibility',
    'PUT /api/assets/:id/compatibility',
    'GET /api/assets/:id/damage',
    'POST /api/assets/:id/damage',
    'PATCH /api/assets/:id/damage/:damage_id',
    'GET /api/assets/:id/incidents',
    'POST /api/assets/:id/incidents',
    'PATCH /api/assets/:id/incidents/:incident_id',
    'GET /api/assets/:id/fuel-energy',
    'POST /api/assets/:id/fuel-energy',
    'GET /api/assets/:id/reefer-controls',
    'PUT /api/assets/:id/reefer-controls',
    'GET /api/assets/:id/reefer-temperature-history',
    'POST /api/assets/:id/reefer-temperature-history',
    'GET /api/assets/:id/reefer-alarms',
    'POST /api/assets/:id/reefer-alarms',
    'PATCH /api/assets/:id/reefer-alarms/:alarm_id',
    'GET /api/assets/:id/reefer-calibration',
    'PUT /api/assets/:id/reefer-calibration',
    'GET /api/assets/:id/tire-components',
    'PUT /api/assets/:id/tire-components',
    'GET /api/assets/:id/brake-components',
    'PUT /api/assets/:id/brake-components',
    'GET /api/assets/:id/parts-inventory',
    'PUT /api/assets/:id/parts-inventory',
    'GET /api/assets/:id/vendor-shops',
    'PUT /api/assets/:id/vendor-shops',
    'GET /api/assets/:id/warranties',
    'PUT /api/assets/:id/warranties',
    'GET /api/assets/:id/lease-lifecycle',
    'PUT /api/assets/:id/lease-lifecycle',
    'GET /api/assets/:id/lease-buyout-return',
    'PUT /api/assets/:id/lease-buyout-return',
    'GET /api/assets/:id/accounting-linkage',
    'PUT /api/assets/:id/accounting-linkage',
    'GET /api/assets/:id/depreciation',
    'PUT /api/assets/:id/depreciation',
    'GET /api/assets/:id/replacement-planning',
    'PUT /api/assets/:id/replacement-planning',
    'GET /api/assets/:id/security-theft',
    'PUT /api/assets/:id/security-theft',
    'GET /api/assets/:id/insurance-claims',
    'PUT /api/assets/:id/insurance-claims',
    'GET /api/assets/:id/jurisdiction-rules',
    'PUT /api/assets/:id/jurisdiction-rules',
    'GET /api/assets/:id/permit-routing',
    'PUT /api/assets/:id/permit-routing',
    'GET /api/assets/:id/environmental-compliance',
    'PUT /api/assets/:id/environmental-compliance',
    'GET /api/assets/:id/stale-data-review',
    'PUT /api/assets/:id/stale-data-review',
    'GET /api/assets/:id/ownership-labels',
    'PUT /api/assets/:id/ownership-labels',
    'GET /api/assets/:id/legal-hold',
    'PUT /api/assets/:id/legal-hold',
    'GET /api/assets/:id/record-lock',
    'PUT /api/assets/:id/record-lock',
    'GET /api/assets/:id/lifecycle-state',
    'PUT /api/assets/:id/lifecycle-state',
    'GET /api/assets/:id/approvals',
    'PUT /api/assets/:id/approvals',
    'GET /api/assets/:id/command-event-boundary',
    'PUT /api/assets/:id/command-event-boundary',
    'GET /api/assets/:id/downtime-reason',
    'PUT /api/assets/:id/downtime-reason',
    'GET /api/assets/:id/dvir',
    'POST /api/assets/:id/dvir',
    'PATCH /api/assets/:id/dvir/:dvir_id',
    'GET /api/assets/:id/pre-trip-inspections',
    'POST /api/assets/:id/pre-trip-inspections',
    'PATCH /api/assets/:id/pre-trip-inspections/:inspection_id',
    'GET /api/assets/:id/post-trip-inspections',
    'POST /api/assets/:id/post-trip-inspections',
    'PATCH /api/assets/:id/post-trip-inspections/:inspection_id',
    'GET /api/assets/:id/driver-defects',
    'POST /api/assets/:id/driver-defects',
    'PATCH /api/assets/:id/driver-defects/:defect_id',
    'GET /api/assets/:id/mobile-inspection-drafts',
    'POST /api/assets/:id/mobile-inspection-drafts',
    'PATCH /api/assets/:id/mobile-inspection-drafts/:draft_id',
    'POST /api/assets/:id/mobile-inspection-drafts/:draft_id/submit',
    'GET /api/assets/:id/risk-flags',
    'GET /api/assets/:id/setup-completeness',
    'GET /api/assets/:id/duplicate-candidates',
    'POST /api/assets/:id/duplicate-review',
    'GET /api/assets/:id/assignments',
    'POST /api/assets/:id/assignments',
    'PATCH /api/assets/:id/assignments/:assignment_id',
    'GET /api/assets/:id/maintenance',
    'POST /api/assets/:id/maintenance',
    'PATCH /api/assets/:id/maintenance/:maintenance_id',
    'GET /api/assets/:id/shop-appointments',
    'POST /api/assets/:id/shop-appointments',
    'PATCH /api/assets/:id/shop-appointments/:appointment_id',
    'PUT /api/assets/:id/maintenance-schedule',
    'GET /api/assets/:id/maintenance-documents',
    'PUT /api/assets/:id/maintenance-documents',
    'GET /api/assets/:id/maintenance-hold',
    'PUT /api/assets/:id/maintenance-hold',
    'GET /api/assets/:id/compliance',
    'PUT /api/assets/:id/compliance',
    'GET /api/assets/:id/compliance-hold',
    'PUT /api/assets/:id/compliance-hold',
    'GET /api/assets/:id/dispatch-hold',
    'PUT /api/assets/:id/dispatch-hold',
    'GET /api/assets/:id/retirement',
    'PUT /api/assets/:id/retirement',
    'POST /api/assets/:id/retirement/restore',
    'GET /api/assets/:id/inspections',
    'POST /api/assets/:id/inspections',
    'GET /api/assets/:id/out-of-service',
    'PUT /api/assets/:id/out-of-service',
    'GET /api/assets/:id/documents',
    'POST /api/assets/:id/documents',
    'GET /api/assets/:id/tracking-provider',
    'PUT /api/assets/:id/tracking-provider',
    'GET /api/assets/:id/telematics',
    'POST /api/assets/telematics/webhooks/:provider',
    'GET /api/assets/:id/geofence-events',
    'POST /api/assets/:id/geofence-events',
    'GET /api/assets/:id/location-history',
    'POST /api/assets/:id/location-history',
    'GET /api/assets/:id/utilization',
    'GET /api/assets/:id/utilization-forecast',
    'PUT /api/assets/:id/utilization-forecast',
    'GET /api/assets/:id/costs',
    'PUT /api/assets/:id/costs',
    'GET /api/assets/:id/load-history',
    'POST /api/assets/compliance/alerts/sync'
)

foreach ($Term in $RequiredTerms) {
    if (-not (
        $Docs.Contains($Term) -or
        $Routes.Contains($Term) -or
        $RouteGuide.Contains($Term) -or
        $Criteria.Contains($Term) -or
        $Backend.Contains($Term) -or
        $Frontend.Contains($Term) -or
        $Migration.Contains($Term) -or
        $ScriptSource.Contains($Term)
    )) {
        throw "Missing asset legal hold contract term: $Term"
    }
}

foreach ($Route in $FullAssetRoutes) {
    if (-not $Docs.Contains($Route)) {
        throw "Missing asset legal hold documentation route: $Route"
    }
    if (-not $Routes.Contains($Route)) {
        throw "Missing apiroutes asset legal hold route: $Route"
    }
    if (-not $RouteGuide.Contains($Route)) {
        throw "Missing route guide asset legal hold route: $Route"
    }
}

foreach ($Fragment in @(
    'Support legal hold state, reason, owner, effective date, and release approval.',
    'Block purge and destructive edits while legal hold is active.',
    'Surface legal hold in the inspector.',
    'Audit legal hold changes.',
    'asset legal hold',
    'docs/assets-legal-hold.md',
    'scripts/assets-legal-hold-check.ps1',
    'asset_legal_hold_contract_supports_release_approval_blocks_destructive_routes_and_audits'
)) {
    if (-not $Criteria.Contains($Fragment)) {
        throw "Missing acceptance criteria asset legal hold term: $Fragment"
    }
}

if (-not $Backend.Contains('.route("/:id/legal-hold",')) {
    throw 'Missing backend legal-hold route registration.'
}

if (-not $Frontend.Contains('"Legal Hold"')) {
    throw 'Missing frontend Legal Hold inspector section.'
}

if (-not $Migration.Contains('create table if not exists asset_legal_holds')) {
    throw 'Missing asset legal hold migration table.'
}

Write-Output 'Assets legal hold contract passed.'
