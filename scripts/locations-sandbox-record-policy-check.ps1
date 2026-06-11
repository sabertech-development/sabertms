$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-sandbox-record-policy.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_sandbox_mark_record',
    'location_sandbox_default_production_view',
    'location_sandbox_production_load_block',
    'location_sandbox_export_block',
    'location_sandbox_appointment_automation_block',
    'location_sandbox_geofence_automation_block',
    'location_sandbox_customer_notification_block',
    'location_sandbox_audit'
)

$SourceTerms = @(
    'LocationSandboxRecordPolicy',
    'LocationSandboxSummary',
    'location_sandbox_record_policies',
    'location_is_sandbox_record',
    'location_default_production_view_allows_record',
    'location_sandbox_rows',
    'sandbox_record',
    'test_record',
    'sandbox_reason',
    'sandbox_owner',
    'sandbox_created_at',
    'sandbox_created_by',
    'production_blocked_actions',
    'stable_error',
    'audit_operation',
    'location_sandbox_record_policy_contract_marks_blocks_hides_and_audits'
) + $Controls

$DocTerms = @(
    'Location Sandbox Record Policy',
    'Mark sandbox and test location records explicitly',
    'Prevent sandbox locations from production loads, exports, appointment automation, geofence automation, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'location_sandbox_reason_required',
    'location_sandbox_record_blocked',
    'location_sandbox_default_excludes_record',
    'location_sandbox_audit_failed',
    'location_sandbox_record_policy_update',
    'scripts/locations-sandbox-record-policy-check.ps1'
) + $Controls

$RouteTerms = @(
    'Location sandbox record policy is documented in `docs/locations-sandbox-record-policy.md`',
    'scripts/locations-sandbox-record-policy-check.ps1',
    'LocationSandboxRecordPolicy',
    'LocationSandboxSummary',
    'location_sandbox_record_policies',
    'location_is_sandbox_record',
    'location_default_production_view_allows_record',
    'location_sandbox_rows',
    'Mark sandbox and test location records explicitly',
    'Prevent sandbox locations from production loads, exports, appointment automation, geofence automation, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'sandbox_record',
    'test_record'
) + $Controls

$LocationRoutes = @(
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

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location sandbox policy source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location sandbox policy documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location sandbox policy route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location sandbox record policy is documented[\s\S]*?This sandbox record policy pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location sandbox policy route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location sandbox policy route inventory entry: $Route"
    }
}

Write-Output "Locations sandbox record policy contract passed; route_count=$($LocationRoutes.Count)"
