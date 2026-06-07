$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-lifecycle-state-machine.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredStates = @(
    'onboarding',
    'active',
    'inactive',
    'blocked',
    'compliance hold',
    'insurance hold',
    'do-not-use',
    'archived',
    'restored'
)

$RequiredErrors = @(
    'carrier_lifecycle_onboarding_incomplete',
    'carrier_lifecycle_restore_review_required',
    'carrier_lifecycle_do_not_use_review_required',
    'carrier_lifecycle_archived_restore_required',
    'carrier_lifecycle_compliance_hold_unresolved',
    'carrier_lifecycle_insurance_hold_unresolved',
    'carrier_lifecycle_archive_requires_inactive',
    'carrier_lifecycle_active_prerequisites_missing'
)

$RequiredRoutes = @(
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks'
)

$RequiredDocTerms = @(
    'Carriers Lifecycle State Machine',
    'allowed transitions',
    'blocked transitions',
    'stable error',
    'Side effects',
    'assignment eligibility',
    'audit',
    'docs/carriers-route-documentation.md',
    'scripts/carriers-lifecycle-state-machine-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier lifecycle state machine is documented in `docs/carriers-lifecycle-state-machine.md`',
    'scripts/carriers-lifecycle-state-machine-check.ps1',
    'carrier_lifecycle_allowed_transitions',
    'carrier_lifecycle_blocked_transitions',
    'onboarding, active, inactive, blocked, compliance hold, insurance hold, do-not-use, archived, and restored',
    'allowed transitions',
    'blocked transitions',
    'stable errors',
    'side effects'
)

$RequiredFrontendTerms = @(
    'CarrierLifecycleTransition',
    'CarrierLifecycleBlockedTransition',
    'carrier_lifecycle_allowed_transitions',
    'carrier_lifecycle_blocked_transitions',
    'from_state',
    'to_state',
    'stable_error',
    'side_effects',
    'carrier_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects'
)

$RequiredScriptTerms = @(
    'docs/carriers-lifecycle-state-machine.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers lifecycle state machine contract passed.'
)

$Missing = @()
foreach ($State in $RequiredStates) {
    if ($Docs.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier lifecycle docs state: $State"
    }
    if ($RouteDocs.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes lifecycle state: $State"
    }
    if ($Frontend.IndexOf($State, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend lifecycle state: $State"
    }
}

foreach ($ErrorCode in $RequiredErrors) {
    if ($Docs.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier lifecycle docs stable error: $ErrorCode"
    }
    if ($RouteDocs.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes lifecycle stable error: $ErrorCode"
    }
    if ($Frontend.IndexOf($ErrorCode, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend lifecycle stable error: $ErrorCode"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier lifecycle docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes lifecycle route: $Route"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier lifecycle docs term: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes lifecycle term: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend lifecycle term: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier lifecycle script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers lifecycle state machine contract passed.'
