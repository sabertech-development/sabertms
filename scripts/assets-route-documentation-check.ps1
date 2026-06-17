$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RoutesPath = Join-Path $Root 'apiroutes.md'
$DocsPath = Join-Path $Root 'docs/assets-route-documentation.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'

$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocumentationTerms = @(
    'Asset route documentation is documented in `docs/assets-route-documentation.md`',
    'scripts/assets-route-documentation-check.ps1',
    'request fields',
    'response fields',
    'permissions',
    'stable errors',
    'audit requirements',
    'route dependencies',
    'Update `apiroutes.md` whenever an Assets browser route or API route changes',
    'Treat missing route docs as a production blocker'
)

$BrowserRoutes = @(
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
    '/loads?asset={unit_number}'
)

$ApiRoutes = @(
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

$BackendRouteFragments = @(
    '.route("/", get(list_assets).post(create_asset))',
    '.route("/export", get(export_assets))',
    '.route("/import", post(import_assets))',
    '.route("/import/validate", post(validate_asset_import))',
    '"/compliance/alerts/sync"',
    '"/inspection-templates"',
    '"/inspection-templates/:template_id"',
    '.route("/:id", get(get_asset_detail).patch(update_asset))',
    '"/:id/events"',
    '"/:id/hierarchy"',
    '"/:id/yard"',
    '"/:id/reservations"',
    '"/:id/reservations/:reservation_id"',
    '"/:id/compatibility"',
    '"/:id/damage"',
    '"/:id/damage/:damage_id"',
    '"/:id/incidents"',
    '"/:id/incidents/:incident_id"',
    '"/:id/fuel-energy"',
    '"/:id/reefer-controls"',
    '"/:id/reefer-temperature-history"',
    '"/:id/reefer-alarms"',
    '"/:id/reefer-alarms/:alarm_id"',
    '"/:id/reefer-calibration"',
    '"/:id/tire-components"',
    '"/:id/brake-components"',
    '"/:id/parts-inventory"',
    '"/:id/vendor-shops"',
    '"/:id/warranties"',
    '"/:id/lease-lifecycle"',
    '"/:id/lease-buyout-return"',
    '"/:id/accounting-linkage"',
    '"/:id/depreciation"',
    '"/:id/replacement-planning"',
    '"/:id/security-theft"',
    '"/:id/insurance-claims"',
    '"/:id/jurisdiction-rules"',
    '"/:id/permit-routing"',
    '"/:id/environmental-compliance"',
    '"/:id/stale-data-review"',
    '"/:id/ownership-labels"',
    '"/:id/legal-hold"',
    '"/:id/record-lock"',
    '"/:id/lifecycle-state"',
    '"/:id/approvals"',
    '"/:id/command-event-boundary"',
    '"/:id/downtime-reason"',
    '"/:id/dvir"',
    '"/:id/dvir/:dvir_id"',
    '"/:id/pre-trip-inspections"',
    '"/:id/pre-trip-inspections/:inspection_id"',
    '"/:id/post-trip-inspections"',
    '"/:id/post-trip-inspections/:inspection_id"',
    '"/:id/driver-defects"',
    '"/:id/driver-defects/:defect_id"',
    '"/:id/mobile-inspection-drafts"',
    '"/:id/mobile-inspection-drafts/:draft_id"',
    '"/:id/mobile-inspection-drafts/:draft_id/submit"',
    '"/:id/maintenance"',
    '"/:id/shop-appointments"',
    '"/:id/shop-appointments/:appointment_id"',
    '"/:id/risk-flags"',
    '"/:id/setup-completeness"',
    '"/:id/duplicate-candidates"',
    '"/:id/duplicate-review"',
    '"/:id/maintenance/:maintenance_id"',
    '"/:id/maintenance-schedule"',
    '"/:id/maintenance-documents"',
    '"/:id/maintenance-hold"',
    '"/:id/compliance-hold"',
    '"/:id/dispatch-hold"',
    '"/:id/retirement"',
    '"/:id/retirement/restore"',
    '"/:id/inspections"',
    '"/:id/out-of-service"',
    '"/:id/documents"',
    '"/:id/tracking-provider"',
    '"/:id/telematics"',
    '"/telematics/webhooks/:provider"',
    '"/:id/geofence-events"',
    '"/:id/location-history"',
    '"/:id/utilization"',
    '"/:id/utilization-forecast"',
    '"/:id/costs"',
    '"/:id/compliance"',
    '"/:id/assignments"',
    '"/:id/load-history"',
    '"/:id/assignments/:assignment_id"'
)

$FrontendRouteFragments = @(
    '"/api/assets?limit=25"',
    '"/assets?mode=create"',
    '"/assets?selected_id={}"',
    '"/api/assets/{}"',
    '"/api/assets/{}/assignments"',
    '"/api/assets/{}/maintenance"',
    '"/api/assets/{}/shop-appointments"',
    '"/api/assets/export?"',
    '"/api/assets/inspection-templates"',
    '"/tracking?asset={}"',
    '"/loads?asset={id}"',
    '"/assets/{id}/setup-completeness"',
    '"/assets/{id}/maintenance"',
    '"/assets/{id}/shop-appointments"',
    '"/assets/{id}/compliance"',
    '"/assets/{id}/assignments"',
    '"/assets/{id}/audit"'
)

$RequiredScriptTerms = @(
    'docs/assets-route-documentation.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'Assets route documentation contract passed.'
)

$Missing = @()
foreach ($Fragment in $RequiredDocumentationTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes documentation term: $Fragment"
    }
    if ($Docs.IndexOf($Fragment.Replace('Asset route documentation is documented in `docs/assets-route-documentation.md`', 'Assets route documentation'), [StringComparison]::OrdinalIgnoreCase) -lt 0 -and $Fragment -notlike 'scripts/*') {
        $Missing += "asset route documentation guide term: $Fragment"
    }
}

foreach ($Route in $BrowserRoutes) {
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes browser route: $Route"
    }
    if ($Docs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset route documentation guide browser route: $Route"
    }
}

foreach ($Route in $ApiRoutes) {
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes API route: $Route"
    }
    if ($Docs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset route documentation guide API route: $Route"
    }
}

foreach ($Fragment in $BackendRouteFragments) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend asset route fragment: $Fragment"
    }
}

foreach ($Fragment in $FrontendRouteFragments) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend asset route fragment: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset route documentation script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets route documentation contract passed.'


