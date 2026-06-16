$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$SourcePath = Join-Path $Root 'backend/src/api/assets.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredAreas = @(
    'directory',
    'profile',
    'availability',
    'compatibility',
    'damage',
    'incidents',
    'fuel/energy',
    'reefer controls',
    'reefer temperature history',
    'reefer alarm history',
    'reefer calibration workflow',
    'tire component tracking',
    'brake component tracking',
    'parts inventory linkage',
    'vendor and shop management linkage',
    'warranty tracking',
    'lease lifecycle workflow',
    'lease buyout and return workflow',
    'accounting asset linkage',
    'depreciation tracking',
    'asset replacement planning',
    'asset security and theft workflow',
    'asset insurance claims',
    'regulatory jurisdiction rules',
    'asset permit routing by lane and state',
    'environmental compliance reporting',
    'asset stale data review cycle',
    'asset record locking behavior',
    'asset lifecycle state machine',
    'asset approval workflows',
    'asset command/event boundary rules',
    'downtime reason codes',
    'inspection checklist templates',
    'DVIR',
    'pre-trip inspection workflow',
    'post-trip inspection workflow',
    'driver reported defects',
    'mobile inspection flow',
    'asset geofence events',
    'assignment',
    'maintenance',
    'compliance',
    'documents',
    'telematics',
    'utilization',
    'utilization forecasting',
    'permissions',
    'import',
    'export',
    'monitoring'
)

$RequiredDocTerms = @(
    'Assets Acceptance Criteria',
    'done criteria',
    'measurable evidence',
    'linked tests',
    'production release',
    'review before production release',
    'docs/assets-release-blockers.md',
    'scripts/assets-acceptance-criteria-check.ps1',
    'GET /api/assets',
    'GET /api/assets/:id',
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
    'GET /api/assets/inspection-templates',
    'POST /api/assets/inspection-templates',
    'PATCH /api/assets/inspection-templates/:template_id',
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
    'GET /api/assets/:id/assignments',
    'GET /api/assets/:id/maintenance',
    'GET /api/assets/:id/compliance',
    'GET /api/assets/:id/documents',
    'GET /api/assets/:id/telematics',
    'POST /api/assets/telematics/webhooks/:provider',
    'GET /api/assets/:id/geofence-events',
    'POST /api/assets/:id/geofence-events',
    'GET /api/assets/:id/utilization',
    'GET /api/assets/:id/utilization-forecast',
    'PUT /api/assets/:id/utilization-forecast',
    'POST /api/assets/import/validate',
    'GET /api/assets/export',
    'asset_export',
    'asset_import',
    'redacted_fields',
    'assignment validation'
)

$RequiredRouteDocTerms = @(
    'Asset acceptance criteria are documented in `docs/assets-acceptance-criteria.md`',
    'scripts/assets-acceptance-criteria-check.ps1',
    'asset_acceptance_criteria',
    'directory, profile, availability, compatibility, damage, incidents, fuel/energy, reefer controls, reefer temperature history, reefer alarm history, reefer calibration workflow, tire component tracking, brake component tracking, parts inventory linkage, vendor and shop management linkage, warranty tracking, lease lifecycle workflow, lease buyout and return workflow, accounting asset linkage, depreciation tracking, asset replacement planning, asset security and theft workflow, asset insurance claims, regulatory jurisdiction rules, asset permit routing by lane and state, environmental compliance reporting, asset stale data review cycle, asset record locking behavior, asset lifecycle state machine, asset approval workflows, asset command/event boundary rules, downtime reason codes, inspection checklist templates, DVIR, pre-trip inspection workflow, post-trip inspection workflow, driver reported defects, mobile inspection flow, asset geofence events, assignment, maintenance, compliance, documents, telematics, utilization, utilization forecasting, permissions, import, export, and monitoring',
    'measurable evidence',
    'linked tests',
    'review before production release'
)

$RequiredSourceTerms = @(
    'AssetAcceptanceCriterion',
    'asset_acceptance_criteria',
    'done_criteria',
    'measurable_evidence',
    'linked_tests',
    'production_review',
    'asset_acceptance_criteria_contract_covers_required_done_areas_routes_and_release_review'
)

$RequiredRoutes = @(
    '/assets',
    '/assets?selected_id={asset_id}',
    '/assets?mode=create',
    '/assets?mode=import',
    '/assets/:asset_id/assignments',
    '/assets/:asset_id/maintenance',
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
    'GET /api/assets/:id',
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
    'GET /api/assets/inspection-templates',
    'POST /api/assets/inspection-templates',
    'PATCH /api/assets/inspection-templates/:template_id',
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

$RequiredScriptTerms = @(
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'Assets acceptance criteria contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Area in $RequiredAreas) {
    if ($Docs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset acceptance criteria docs area: $Area"
    }
    if ($RouteDocs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria area: $Area"
    }
    if ($Source.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend acceptance criteria area: $Area"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset acceptance criteria docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredSourceTerms) {
    if ($Source.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend asset acceptance criteria contract: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria route: $Route"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset acceptance criteria script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset acceptance criteria docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets acceptance criteria contract passed.'


