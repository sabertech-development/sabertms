$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0384_asset_record_locking.sql',
    'docs/assets-record-locking.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset record locking file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset record locking is documented in `docs/assets-record-locking.md`',
    'asset_record_locks',
    'AssetRecordLockRecord',
    'AssetRecordLockView',
    'AssetRecordLockMutationRequest',
    'validate_asset_record_lock_request',
    'asset_record_lock_view',
    'asset_record_lock_audit_event',
    'asset_record_lock_updated',
    'asset_record_lock_audit_failed',
    'asset profile',
    'assignments',
    'maintenance',
    'compliance',
    'documents',
    'telematics profile',
    'holds',
    'concurrent edits',
    'overwrite warning',
    'preserved version',
    'GET /api/assets/:id/record-lock',
    'PUT /api/assets/:id/record-lock',
    'Record Lock'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset record locking contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-record-locking.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset record locking documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets record locking contract passed.'
