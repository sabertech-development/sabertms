$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-dvir-support.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/assets-route-documentation.md'
$AcceptancePath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0326_asset_dvir_support.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$RouteGuide = Get-Content -Raw -LiteralPath $RouteDocsPath
$Acceptance = Get-Content -Raw -LiteralPath $AcceptancePath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }

$RequiredTerms = @(
    'Asset DVIR support is documented in `docs/assets-dvir-support.md`',
    'asset_dvir_reports',
    'AssetDvirReportRecord',
    'AssetDvirReportView',
    'AssetDvirReportMutationRequest',
    'validate_asset_dvir_report_request',
    'asset_dvir_report_audit_event',
    'asset_dvir_report_created',
    'asset_dvir_report_updated',
    'asset_dvir_report_audit_failed',
    'driver vehicle inspection reports',
    'pre_trip',
    'post_trip',
    'driver signature',
    'mechanic review',
    'repair certification',
    'release status',
    'unresolved critical defects',
    'asset hold applied',
    'GET /api/assets/:id/dvir',
    'POST /api/assets/:id/dvir',
    'PATCH /api/assets/:id/dvir/:dvir_id',
    'DVIR',
    'Assets DVIR support contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredTerms) {
    if (
        $Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteGuide.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Acceptance.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0
    ) {
        $Missing += "DVIR term: $Term"
    }
}

if ($Docs.IndexOf('adds no IBM deployment route, STLoads mutation route, build step, commit, or git push', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'DVIR docs must explicitly exclude IBM deployment, STLoads mutation, build, commit, and push'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets DVIR support contract passed.'
