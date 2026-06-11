$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0330_asset_mobile_inspection_flow.sql',
    'docs/assets-mobile-inspection-flow.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required mobile inspection flow file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset mobile inspection flow is documented in `docs/assets-mobile-inspection-flow.md`',
    'asset_mobile_inspection_drafts',
    'AssetMobileInspectionDraftRecord',
    'AssetMobileInspectionDraftView',
    'AssetMobileInspectionDraftMutationRequest',
    'validate_asset_mobile_inspection_draft_request',
    'asset_mobile_inspection_draft_audit_event',
    'asset_mobile_inspection_draft_saved',
    'asset_mobile_inspection_draft_submitted',
    'asset_mobile_inspection_draft_audit_failed',
    'mobile-friendly inspection forms',
    'offline-safe draft',
    'required photos',
    'required signatures',
    'mobile viewport',
    'GET /api/assets/:id/mobile-inspection-drafts',
    'POST /api/assets/:id/mobile-inspection-drafts',
    'PATCH /api/assets/:id/mobile-inspection-drafts/:draft_id',
    'POST /api/assets/:id/mobile-inspection-drafts/:draft_id/submit',
    'Mobile Inspection'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing mobile inspection flow contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-mobile-inspection-flow.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Mobile inspection flow documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets mobile inspection flow contract passed.'
