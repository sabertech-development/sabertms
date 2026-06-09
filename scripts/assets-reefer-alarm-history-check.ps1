$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-reefer-alarm-history.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0312_asset_reefer_alarm_history.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset reefer alarm history is documented in `docs/assets-reefer-alarm-history.md`',
    'alarm code, severity, timestamp, cleared state, cleared by, and provider',
    'Route unresolved critical alarms to Tasks',
    'Link alarm records to maintenance issues',
    'Audit alarm clear actions',
    'asset_reefer_alarms',
    'AssetReeferAlarmRecord',
    'AssetReeferAlarmView',
    'AssetReeferAlarmHistoryResponse',
    'AssetReeferAlarmCreateRequest',
    'AssetReeferAlarmUpdateRequest',
    'validate_asset_reefer_alarm_create_request',
    'validate_asset_reefer_alarm_update_request',
    'asset_reefer_alarm_severity_label',
    'asset_reefer_alarm_audit_event',
    'asset_reefer_alarm_created',
    'asset_reefer_alarm_cleared',
    'asset_reefer_alarm_audit_failed',
    'GET /api/assets/:id/reefer-alarms',
    'POST /api/assets/:id/reefer-alarms',
    'PATCH /api/assets/:id/reefer-alarms/:alarm_id',
    '/assets?selected_id={asset_id}',
    'Reefer Alarms',
    'Tasks route',
    'Maintenance issue',
    'Assets reefer alarm history contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredArtifactTerms) {
    if (
        $Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0
    ) {
        $Missing += "asset reefer alarm history term: $Term"
    }
}

foreach ($Term in @('scripts/assets-reefer-alarm-history-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset reefer alarm history script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden reefer alarm history docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets reefer alarm history contract passed.'
