$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'frontend/src/pages/shippers.rs'
$DocPath = Join-Path $Root 'docs/shippers-legal-hold.md'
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
    'ShipperLegalHoldWorkflowStep',
    'ShipperLegalHoldSummary',
    'shipper_legal_hold_workflow_steps',
    'shipper_legal_hold_rows',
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
    'shipper_legal_hold_contract_tracks_state_blocks_destructive_actions_and_audits'
) + $Steps

$DocTerms = @(
    'Shippers Legal Hold',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'shipper_legal_hold_query_failed',
    'shipper_legal_hold_reason_required',
    'shipper_legal_hold_owner_required',
    'shipper_legal_hold_active',
    'shipper_legal_hold_release_approval_required',
    'shipper_legal_hold_audit_failed',
    'shipper_legal_hold_placed',
    'shipper_legal_hold_released',
    'shipper_legal_hold_blocked_action',
    'shipper_legal_hold_update',
    'scripts/shippers-legal-hold-check.ps1'
) + $Steps

$RouteTerms = @(
    'Shipper legal hold is documented in `docs/shippers-legal-hold.md`',
    'scripts/shippers-legal-hold-check.ps1',
    'ShipperLegalHoldWorkflowStep',
    'shipper_legal_hold_workflow_steps',
    'legal hold state, reason, owner, effective date, and release approval',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'shipper_legal_hold_query_failed',
    'shipper_legal_hold_reason_required',
    'shipper_legal_hold_owner_required',
    'shipper_legal_hold_active',
    'shipper_legal_hold_release_approval_required',
    'shipper_legal_hold_audit_failed',
    'shipper_legal_hold_placed',
    'shipper_legal_hold_released',
    'shipper_legal_hold_blocked_action',
    'shipper_legal_hold_update'
) + $Steps

$ShipperRoutes = @(
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences',
    'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins',
    'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups',
    'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality',
    'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block',
    'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete',
    'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/shippers/:id/tasks',
    'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules',
    'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules',
    'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules',
    'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents',
    'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults',
    'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules',
    'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

if ($ShipperRoutes.Count -ne 59) {
    throw "Expected 59 Shipper routes, found $($ShipperRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) {
        throw "Missing Shipper legal hold source term: $Term"
    }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) {
        throw "Missing Shipper legal hold documentation term: $Term"
    }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) {
        throw "Missing Shipper legal hold route documentation term: $Term"
    }
}

foreach ($Term in @(
    'docs/shippers-legal-hold.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Support legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'Shippers legal hold contract passed.'
)) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing Shipper legal hold script term: $Term"
    }
}

$RouteSection = [regex]::Match($Routes, 'Shipper legal hold is documented[\s\S]*?This legal hold pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Shipper legal hold route documentation section.'
}

foreach ($Route in $ShipperRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Shipper legal hold route inventory entry: $Route"
    }
}

Write-Output "Shippers legal hold contract passed; route_count=$($ShipperRoutes.Count)"
