$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0331_asset_telematics_webhook_intake.sql',
    'docs/assets-telematics-webhook-intake.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required telematics webhook intake file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset telematics webhook intake is documented in `docs/assets-telematics-webhook-intake.md`',
    'asset_telematics_webhook_events',
    'AssetTelematicsWebhookRequest',
    'AssetTelematicsWebhookResponse',
    'validate_asset_telematics_webhook_request',
    'asset_telematics_webhook_signature_valid',
    'asset_telematics_webhook_event_ingested',
    'asset_telematics_webhook_duplicate_suppressed',
    'asset_telematics_webhook_audit_failed',
    'provider pings',
    'location events',
    'odometer events',
    'reefer readings',
    'alarms',
    'device health',
    'provider signature',
    'shared secret',
    'deduplicate repeated events',
    'Audit webhook ingestion',
    'POST /api/assets/telematics/webhooks/:provider'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing telematics webhook intake contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-telematics-webhook-intake.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Telematics webhook intake documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets telematics webhook intake contract passed.'
