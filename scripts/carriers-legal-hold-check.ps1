$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-legal-hold.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$steps = @(
    'legal_hold_read_state',
    'legal_hold_place',
    'legal_hold_active_blockers',
    'legal_hold_release_approval',
    'legal_hold_audit'
)

$sourceTerms = @(
    'CarrierLegalHoldWorkflowStep',
    'CarrierLegalHoldSummary',
    'carrier_legal_hold_workflow_steps',
    'carrier_legal_hold_rows',
    'legal_hold_state',
    'hold_reason',
    'hold_owner',
    'effective_at',
    'release_approval',
    'blocked_actions',
    'stable_error',
    'audit_operation',
    'carrier_legal_hold_contract_tracks_state_blocks_destructive_actions_and_audits'
) + $steps

$docTerms = @(
    'Carrier Legal Hold',
    'legal hold state',
    'reason',
    'owner',
    'effective date',
    'release approval',
    'Block purge and destructive edits',
    'Surface legal hold in the inspector',
    'Audit legal hold changes',
    'carrier_legal_hold_query_failed',
    'carrier_legal_hold_reason_required',
    'carrier_legal_hold_active',
    'carrier_legal_hold_release_approval_required',
    'carrier_legal_hold_audit_failed',
    'scripts/carriers-legal-hold-check.ps1'
) + $steps

$routeTerms = @(
    'Carrier legal hold is documented in `docs/carriers-legal-hold.md`',
    'scripts/carriers-legal-hold-check.ps1',
    'CarrierLegalHoldWorkflowStep',
    'carrier_legal_hold_workflow_steps',
    'legal hold state, reason, owner, effective date, and release approval',
    'Block purge and destructive edits while legal hold is active',
    'Surface legal hold in the inspector',
    'Audit legal hold changes'
) + $steps

$carrierRoutes = @(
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

foreach ($term in $sourceTerms) {
    if (-not $source.Contains($term)) {
        throw "Missing carrier legal hold source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing carrier legal hold documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing carrier legal hold route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Carrier legal hold is documented[\s\S]*?This legal hold pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier legal hold route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier legal hold route inventory entry: $route"
    }
}

Write-Output "Carriers legal hold contract passed; route_count=$($carrierRoutes.Count)"
