$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-legal-hold.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Steps = @(
    'legal_hold_read_state',
    'legal_hold_place',
    'legal_hold_active_blockers',
    'legal_hold_release_approval',
    'legal_hold_audit'
)

$SourceTerms = @(
    'LocationLegalHoldWorkflowStep',
    'LocationLegalHoldSummary',
    'location_legal_hold_workflow_steps',
    'location_legal_hold_rows',
    'legal_hold_state',
    'hold_reason',
    'hold_owner',
    'effective_at',
    'release_approval',
    'release_reason',
    'released_at',
    'blocked_actions',
    'stable_error',
    'audit_operation',
    'location_legal_hold_contract_tracks_state_blocks_destructive_actions_and_audits'
) + $Steps

$DocTerms = @(
    'Locations Legal Hold',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'location_legal_hold_query_failed',
    'location_legal_hold_reason_required',
    'location_legal_hold_owner_required',
    'location_legal_hold_active',
    'location_legal_hold_release_approval_required',
    'location_legal_hold_audit_failed',
    'location_legal_hold_placed',
    'location_legal_hold_released',
    'location_legal_hold_blocked_action',
    'location_legal_hold_update',
    'scripts/locations-legal-hold-check.ps1'
) + $Steps

$RouteTerms = @(
    'Location legal hold is documented in `docs/locations-legal-hold.md`',
    'scripts/locations-legal-hold-check.ps1',
    'LocationLegalHoldWorkflowStep',
    'location_legal_hold_workflow_steps',
    'legal hold state, reason, owner, effective date, and release approval',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'location_legal_hold_query_failed',
    'location_legal_hold_reason_required',
    'location_legal_hold_owner_required',
    'location_legal_hold_active',
    'location_legal_hold_release_approval_required',
    'location_legal_hold_audit_failed',
    'location_legal_hold_placed',
    'location_legal_hold_released',
    'location_legal_hold_blocked_action',
    'location_legal_hold_update',
    'Locations legal hold contract passed.'
) + $Steps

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
    if (-not $Source.Contains($Term)) { throw "Missing Location legal hold source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location legal hold documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location legal hold route documentation term: $Term" }
}

foreach ($Term in @(
    'docs/locations-legal-hold.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'Locations legal hold contract passed.'
)) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing Location legal hold script term: $Term"
    }
}

$RouteSection = [regex]::Match($Routes, 'Location legal hold is documented[\s\S]*?This legal hold pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location legal hold route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location legal hold route inventory entry: $Route"
    }
}

Write-Output "Locations legal hold contract passed; route_count=$($LocationRoutes.Count)"
