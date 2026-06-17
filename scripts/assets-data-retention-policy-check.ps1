$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-data-retention-policy.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteGuidePath = Join-Path $Root 'docs/assets-route-documentation.md'
$CriteriaPath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $RouteGuidePath, $CriteriaPath, $BackendPath)) {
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
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDomains = @(
    'profile',
    'assignments',
    'maintenance',
    'compliance',
    'telematics',
    'inspections',
    'documents',
    'incidents',
    'events',
    'audit'
)

$RequiredBackendTerms = @(
    'AssetDataRetentionPolicy',
    'AssetRetentionClassification',
    'asset_data_retention_policies',
    'asset_data_retention_classification',
    'data_domain',
    'retention_period',
    'retention_trigger',
    'legal_hold_override',
    'purge_eligibility',
    'data_owner',
    'stable_error',
    'LegalHoldRetained',
    'ActiveReferenceRetained',
    'RetentionWindowOpen',
    'PurgeEligible',
    'asset_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility'
)

$RequiredDocTerms = @(
    'Assets Data Retention Policy',
    'Asset data retention policy is documented in `docs/assets-data-retention-policy.md`',
    'Define retention periods for profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit.',
    'Respect legal hold overrides.',
    'Document purge eligibility.',
    'Add tests for retention classification.',
    'retention classification',
    'legal hold overrides',
    'purge eligibility',
    'asset_data_retention_legal_hold_active',
    'asset_data_retention_purge_blocked',
    'asset_data_retention_policy_required',
    'scripts/assets-data-retention-policy-check.ps1',
    'Assets data retention policy contract passed.'
)

$RequiredRouteDocTerms = @(
    'Asset data retention policy is documented in `docs/assets-data-retention-policy.md`',
    'scripts/assets-data-retention-policy-check.ps1',
    'AssetDataRetentionPolicy',
    'AssetRetentionClassification',
    'asset_data_retention_policies',
    'asset_data_retention_classification',
    'profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit',
    'Define retention periods for profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'asset_data_retention_legal_hold_active',
    'asset_data_retention_purge_blocked',
    'asset_data_retention_policy_required',
    'Assets data retention policy contract passed.'
)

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

foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "asset retention docs domain: $Domain" }
    if ($Routes.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes asset retention domain: $Domain" }
    if ($Backend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend asset retention domain: $Domain" }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "asset retention backend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "asset retention docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes asset retention term: $Fragment" }
    if ($RouteGuide.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "route guide asset retention term: $Fragment" }
}

foreach ($Fragment in @('asset data retention policy', 'docs/assets-data-retention-policy.md', 'scripts/assets-data-retention-policy-check.ps1', 'asset_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility')) {
    if ($Criteria.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "acceptance criteria asset retention term: $Fragment" }
}

foreach ($Route in $FullAssetRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "asset retention docs route: $Route" }
    if ($Routes.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes asset retention route: $Route" }
    if ($RouteGuide.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "route guide asset retention route: $Route" }
}

foreach ($Fragment in @(
    'docs/assets-data-retention-policy.md',
    'apiroutes.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'backend/src/api/assets.rs',
    'Define retention periods for profile, assignments, maintenance, compliance, telematics, inspections, documents, incidents, events, and audit.',
    'Respect legal hold overrides.',
    'Document purge eligibility.',
    'Add tests for retention classification.',
    'asset_data_retention_legal_hold_active',
    'asset_data_retention_purge_blocked',
    'asset_data_retention_policy_required',
    'Assets data retention policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "asset retention script term: $Fragment" }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets data retention policy contract passed.'
