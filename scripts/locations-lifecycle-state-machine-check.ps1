$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-lifecycle-state-machine.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredStates = @('active', 'inactive', 'blocked', 'needs review', 'archived', 'geocode review', 'restored')
$RequiredErrors = @(
    'location_lifecycle_restore_review_required',
    'location_lifecycle_archived_restore_required',
    'location_lifecycle_geocode_review_unresolved',
    'location_lifecycle_review_completion_required',
    'location_lifecycle_archive_requires_review',
    'location_lifecycle_restore_prerequisites_missing',
    'location_lifecycle_restored_review_required',
    'location_lifecycle_geocode_evidence_required'
)
$RequiredRoutes = @(
    'GET /api/locations?q={query}&limit={limit}',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block',
    'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore',
    'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive',
    'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore',
    'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks'
)

$FullLocationRoutes = @(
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

$RequiredDocTerms = @(
    'Locations Lifecycle State Machine',
    'allowed transitions',
    'blocked transitions',
    'Stable error',
    'Side effects',
    'operational behavior',
    'audit',
    'docs/locations-route-documentation.md',
    'scripts/locations-lifecycle-state-machine-check.ps1'
)
$RequiredRouteDocTerms = @(
    'Location lifecycle state machine is documented in `docs/locations-lifecycle-state-machine.md`',
    'scripts/locations-lifecycle-state-machine-check.ps1',
    'location_lifecycle_allowed_transitions',
    'location_lifecycle_blocked_transitions',
    'active, inactive, blocked, needs review, archived, geocode review, and restored',
    'allowed transitions',
    'blocked transitions',
    'stable errors',
    'side effects'
)
$RequiredBackendTerms = @(
    'LocationLifecycleTransition',
    'LocationLifecycleBlockedTransition',
    'location_lifecycle_allowed_transitions',
    'location_lifecycle_blocked_transitions',
    'from_state',
    'to_state',
    'stable_error',
    'side_effects',
    'location_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects'
)
$RequiredScriptTerms = @(
    'docs/locations-lifecycle-state-machine.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Locations lifecycle state machine contract passed.'
)

$Missing = @()
foreach ($State in $RequiredStates) {
    if ($Docs.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location lifecycle docs state: $State" }
    if ($RouteDocs.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes lifecycle state: $State" }
    if ($Backend.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend lifecycle state: $State" }
}
foreach ($ErrorCode in $RequiredErrors) {
    if ($Docs.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) { $Missing += "location lifecycle docs stable error: $ErrorCode" }
    if ($RouteDocs.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes lifecycle stable error: $ErrorCode" }
    if ($Backend.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend lifecycle stable error: $ErrorCode" }
}
foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location lifecycle docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes lifecycle route: $Route" }
}
foreach ($Route in $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location lifecycle full route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes full route: $Route" }
}
foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location lifecycle docs term: $Fragment" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes lifecycle term: $Fragment" }
}
foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend lifecycle term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location lifecycle script term: $Fragment" }
}
if ($FullLocationRoutes.Count -ne 51) { $Missing += "location lifecycle full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations lifecycle state machine contract passed.'
