$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RoutesPath = Join-Path $Root 'apiroutes.md'
$DocsPath = Join-Path $Root 'docs/assets-activity-feed.md'
$RouteDocsPath = Join-Path $Root 'docs/assets-route-documentation.md'
$CriteriaPath = Join-Path $Root 'docs/assets-acceptance-criteria.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'

$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Criteria = Get-Content -Raw -LiteralPath $CriteriaPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'Asset activity feed',
    'Show recent asset activity in the inspector.',
    'Include actor, timestamp, action, source route, and linked record.',
    'Keep activity feed bounded.',
    'Add tests for activity ordering.',
    'GET /api/assets/:id',
    'GET /api/assets/:id/events',
    'Activity',
    'AssetEventStreamRecord',
    'asset_audit_events',
    'asset_activity_detail_rows',
    'asset_activity_ordered_events',
    'asset_activity_feed_limit',
    'asset_activity_action_label',
    'asset_activity_actor',
    'asset_activity_linked_record',
    'ASSET_ACTIVITY_FEED_LIMIT',
    'asset_activity_feed_orders_events_and_shows_route_actor_link',
    'docs/assets-activity-feed.md',
    'scripts/assets-activity-feed-check.ps1'
)

$FrontendTerms = @(
    'Activity',
    'asset_activity_detail_rows',
    'asset_activity_ordered_events',
    'asset_activity_feed_limit',
    'asset_activity_action_label',
    'asset_activity_actor',
    'asset_activity_linked_record',
    'ASSET_ACTIVITY_FEED_LIMIT',
    'asset_activity_feed_orders_events_and_shows_route_actor_link',
    'actor:',
    'source route:',
    'linked record:'
)

$Missing = New-Object System.Collections.Generic.List[string]

foreach ($Term in $RequiredTerms) {
    if (-not $Docs.Contains($Term)) { $Missing.Add("activity feed docs term: $Term") }
    if (-not $Routes.Contains($Term)) { $Missing.Add("apiroutes activity feed term: $Term") }
    if (-not $RouteDocs.Contains($Term)) { $Missing.Add("route docs activity feed term: $Term") }
    if (-not $Criteria.Contains($Term)) { $Missing.Add("acceptance criteria activity feed term: $Term") }
}

foreach ($Term in $FrontendTerms) {
    if (-not $Frontend.Contains($Term)) { $Missing.Add("frontend activity feed term: $Term") }
}

foreach ($Term in @('asset activity feed', 'docs/assets-activity-feed.md', 'scripts/assets-activity-feed-check.ps1')) {
    if (-not $Backend.Contains($Term)) { $Missing.Add("backend acceptance activity feed term: $Term") }
}

foreach ($Term in $RequiredTerms) {
    if (-not $ScriptSource.Contains($Term)) { $Missing.Add("activity feed checker self term: $Term") }
}

if ($Missing.Count -gt 0) {
    throw "Assets activity feed contract missing: $($Missing -join '; ')"
}

Write-Output 'Assets activity feed contract passed.'
