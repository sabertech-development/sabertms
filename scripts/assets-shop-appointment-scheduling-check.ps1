$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-shop-appointment-scheduling.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteGuidePath = Join-Path $Root 'docs/assets-route-documentation.md'
$CriteriaPath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$AppPath = Join-Path $Root 'frontend/src/app.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0404_asset_shop_appointment_scheduling.sql'

$Files = @(
    $DocsPath,
    $RoutesPath,
    $RouteGuidePath,
    $CriteriaPath,
    $BackendPath,
    $FrontendPath,
    $AppPath,
    $MigrationPath
)

foreach ($Path in $Files) {
    if (-not (Test-Path -LiteralPath $Path)) {
        Write-Error "missing required file: $Path"
    }
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteGuide = Get-Content -Raw -LiteralPath $RouteGuidePath
$Criteria = Get-Content -Raw -LiteralPath $CriteriaPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$App = Get-Content -Raw -LiteralPath $AppPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'Shop appointment scheduling is documented in `docs/assets-shop-appointment-scheduling.md`',
    'scripts/assets-shop-appointment-scheduling-check.ps1',
    'backend/migrations/0404_asset_shop_appointment_scheduling.sql',
    'Store shop appointment date, vendor, location, status, owner, and required work',
    'Link appointments to maintenance issues and asset availability',
    'Surface appointment conflicts',
    'Audit appointment changes',
    'AssetShopAppointmentRecord',
    'AssetShopAppointmentListResponse',
    'AssetShopAppointmentMutationResponse',
    'asset_shop_appointments',
    'asset_shop_appointment_created',
    'asset_shop_appointment_updated',
    'asset_shop_appointment_audit_event',
    'asset_shop_appointment_update_audit_event',
    'asset_shop_appointment_conflict_lookup_failed',
    'asset_shop_appointment_workflow_validates_create_and_update_payloads',
    'asset_shop_appointment_route_and_migration_contracts_are_registered',
    'Shop Appointments',
    'asset_shop_appointment_rows',
    'asset_shop_appointment_detail_rows',
    'AssetShopAppointmentsPage',
    'Assets shop appointment scheduling contract passed.'
)

$RoutesRequired = @(
    '/assets/:asset_id/shop-appointments',
    'GET /api/assets/:id/shop-appointments',
    'POST /api/assets/:id/shop-appointments',
    'PATCH /api/assets/:id/shop-appointments/:appointment_id'
)

$StableErrors = @(
    'asset_shop_appointment_date_required',
    'asset_shop_appointment_date_invalid',
    'asset_shop_appointment_vendor_required',
    'asset_shop_appointment_location_required',
    'asset_shop_appointment_status_invalid',
    'asset_shop_appointment_owner_required',
    'asset_shop_appointment_required_work_required',
    'asset_shop_appointment_maintenance_issue_invalid',
    'asset_shop_appointment_maintenance_issue_lookup_failed',
    'asset_shop_appointment_update_required',
    'asset_shop_appointment_reason_required',
    'asset_shop_appointment_query_failed',
    'asset_shop_appointment_lookup_failed',
    'asset_shop_appointment_create_failed',
    'asset_shop_appointment_update_failed',
    'asset_shop_appointment_audit_failed',
    'asset_shop_appointment_update_audit_failed'
)

$MigrationTerms = @(
    'asset_shop_appointments',
    'appointment_at',
    'vendor',
    'location',
    'status',
    'owner',
    'required_work',
    'maintenance_issue_id',
    'availability_status',
    'availability_blocked',
    'conflict',
    'conflict_reason',
    'asset_shop_appointments_company_asset_time_idx',
    'asset_shop_appointments_company_conflict_idx',
    'asset_shop_appointments_company_active_window_idx'
)

foreach ($Term in $RequiredTerms) {
    if (-not (
        $Docs.Contains($Term) -or
        $Routes.Contains($Term) -or
        $RouteGuide.Contains($Term) -or
        $Criteria.Contains($Term) -or
        $Backend.Contains($Term) -or
        $Frontend.Contains($Term) -or
        $App.Contains($Term) -or
        $Migration.Contains($Term) -or
        $ScriptSource.Contains($Term)
    )) {
        Write-Error "missing shop appointment scheduling term: $Term"
    }
}

foreach ($Route in $RoutesRequired) {
    if (-not ($Docs.Contains($Route) -and $Routes.Contains($Route) -and $RouteGuide.Contains($Route))) {
        Write-Error "missing shop appointment scheduling route coverage: $Route"
    }
}

foreach ($ErrorCode in $StableErrors) {
    if (-not ($Backend.Contains($ErrorCode) -and $Routes.Contains($ErrorCode))) {
        Write-Error "missing shop appointment stable error: $ErrorCode"
    }
}

foreach ($Term in $MigrationTerms) {
    if (-not $Migration.Contains($Term)) {
        Write-Error "missing shop appointment migration term: $Term"
    }
}

if (-not ($App.Contains('/assets/:asset_id/shop-appointments') -and $Frontend.Contains('/api/assets/{}/shop-appointments'))) {
    Write-Error 'frontend shop appointment route is not registered'
}

Write-Output 'Assets shop appointment scheduling contract passed.'
