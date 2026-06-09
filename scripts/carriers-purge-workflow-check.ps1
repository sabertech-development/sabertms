$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-purge-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $FrontendPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSteps = @(
    'admin_permission_gate',
    'retention_eligibility_check',
    'affected_records_preview',
    'legal_hold_block',
    'active_operational_reference_block',
    'purge_confirmation',
    'audit_decision'
)

$RequiredFrontendTerms = @(
    'CarrierPurgeWorkflowStep',
    'carrier_purge_workflow_steps',
    'step_key',
    'required_permission',
    'required_evidence',
    'blocked_when',
    'stable_error',
    'audit_operation',
    'carrier_purge_workflow_contract_requires_admin_preview_blockers_and_audit'
)

$RequiredDocTerms = @(
    'Carrier Purge Workflow',
    'admin permission',
    'retention eligibility',
    'Preview affected records',
    'legal hold',
    'active operational references',
    'Audit purge decisions',
    'carrier_purge_permission_denied',
    'carrier_purge_retention_not_eligible',
    'carrier_purge_legal_hold_active',
    'carrier_purge_active_reference_exists',
    'carrier_purge_decision',
    'scripts/carriers-purge-workflow-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier purge workflow is documented in `docs/carriers-purge-workflow.md`',
    'scripts/carriers-purge-workflow-check.ps1',
    'CarrierPurgeWorkflowStep',
    'carrier_purge_workflow_steps',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions'
)

$RequiredRoutes = @(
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

foreach ($Step in $RequiredSteps) {
    if ($Docs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier purge docs step: $Step" }
    if ($RouteDocs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier purge step: $Step" }
    if ($Frontend.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend carrier purge step: $Step" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier purge frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "carrier purge docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes carrier purge term: $Fragment" }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "carrier purge docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes carrier purge route: $Route" }
}

foreach ($Fragment in @(
    'docs/carriers-purge-workflow.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers purge workflow contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier purge script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers purge workflow contract passed.'
