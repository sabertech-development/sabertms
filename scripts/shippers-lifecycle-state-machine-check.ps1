$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$Docs = Get-Content -Raw -LiteralPath (Join-Path $Root 'docs/shippers-lifecycle-state-machine.md')
$RouteDocs = Get-Content -Raw -LiteralPath (Join-Path $Root 'apiroutes.md')
$Source = Get-Content -Raw -LiteralPath (Join-Path $Root 'frontend/src/pages/shippers.rs')
$Script = Get-Content -Raw -LiteralPath $PSCommandPath

$Required = @(
    'ShipperLifecycleTransition',
    'ShipperLifecycleBlockedTransition',
    'shipper_lifecycle_allowed_transitions',
    'shipper_lifecycle_blocked_transitions',
    'shipper_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects',
    'allowed transitions',
    'blocked transitions',
    'stable_error',
    'side_effects',
    'operational eligibility',
    'shipper_lifecycle_onboarding_incomplete',
    'shipper_lifecycle_restore_review_required',
    'shipper_lifecycle_archived_restore_required',
    'shipper_lifecycle_review_completion_required',
    'shipper_lifecycle_archive_requires_review',
    'shipper_lifecycle_restore_prerequisites_missing',
    'shipper_lifecycle_restored_review_required',
    'shipper_lifecycle_active_prerequisites_missing',
    'docs/shippers-lifecycle-state-machine.md',
    'scripts/shippers-lifecycle-state-machine-check.ps1',
    'Shippers lifecycle state machine contract passed.'
)

$States = @('onboarding', 'active', 'inactive', 'blocked', 'needs review', 'archived', 'restored')

$Routes = @(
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

foreach ($Fragment in $Required) {
    foreach ($Content in @($Docs, $RouteDocs, $Source, $Script)) {
        if ($Content.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            throw "Missing Shipper lifecycle fragment: $Fragment"
        }
    }
}

foreach ($Fragment in $States) {
    foreach ($Content in @($Docs, $RouteDocs, $Source)) {
        if ($Content.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            throw "Missing Shipper lifecycle state: $Fragment"
        }
    }
}

foreach ($Route in $Routes) {
    foreach ($Content in @($Docs, $RouteDocs)) {
        if ($Content.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
            throw "Missing Shipper lifecycle route: $Route"
        }
    }
}

Write-Output 'Shippers lifecycle state machine contract passed.'
