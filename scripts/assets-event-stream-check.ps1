$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RoutesPath = Join-Path $Root 'apiroutes.md'
$DocsPath = Join-Path $Root 'docs/assets-event-stream.md'
$RouteDocsPath = Join-Path $Root 'docs/assets-route-documentation.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'

$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'Asset event stream',
    'Record assignment, status, maintenance, compliance, inspection, telematics, document, hold, reservation, damage, accident, and audit events.',
    'Create `GET /api/assets/:id/events`.',
    'Support event category filters.',
    'Redact sensitive event payload fields.',
    'GET /api/assets/:id/events',
    'AssetEventStreamResponse',
    'AssetEventStreamRecord',
    'AssetEventStreamQuery',
    'asset_event_stream_response',
    'fetch_asset_event_stream',
    'asset_event_stream_redact_payload',
    'asset_event_stream_category_invalid',
    'asset_event_stream_query_failed',
    'requested_categories',
    'redacted_fields',
    'asset_audit_events',
    'Event Stream',
    'docs/assets-event-stream.md',
    'scripts/assets-event-stream-check.ps1'
)

$RequiredCategories = @(
    'assignment',
    'status',
    'maintenance',
    'compliance',
    'inspection',
    'telematics',
    'document',
    'hold',
    'reservation',
    'damage',
    'accident',
    'audit'
)

$BackendTerms = @(
    'async fn list_asset_events',
    '.route("/:id/events", get(list_asset_events))',
    'asset_event_stream_query_categories',
    'asset_event_stream_normalize_category',
    'fetch_asset_event_stream',
    'asset_event_stream_response',
    'asset_event_stream_redact_payload',
    'asset_event_stream_contract_records_filters_redacts_and_routes'
)

$FrontendTerms = @(
    'Event Stream',
    'AssetEventStreamResponse',
    'AssetEventStreamRecord',
    'asset_event_stream_detail_rows',
    'redacted_fields',
    'event_route'
)

$Missing = New-Object System.Collections.Generic.List[string]

foreach ($Term in $RequiredTerms) {
    if (-not $Docs.Contains($Term)) { $Missing.Add("event stream docs term: $Term") }
    if (-not $Routes.Contains($Term)) { $Missing.Add("apiroutes event stream term: $Term") }
    if (-not $RouteDocs.Contains($Term)) { $Missing.Add("route docs event stream term: $Term") }
}

foreach ($Category in $RequiredCategories) {
    if (-not $Docs.Contains($Category)) { $Missing.Add("event stream docs category: $Category") }
    if (-not $Backend.Contains($Category)) { $Missing.Add("backend event stream category: $Category") }
}

foreach ($Term in $BackendTerms) {
    if (-not $Backend.Contains($Term)) { $Missing.Add("backend event stream term: $Term") }
}

foreach ($Term in $FrontendTerms) {
    if (-not $Frontend.Contains($Term)) { $Missing.Add("frontend event stream term: $Term") }
}

foreach ($Term in $RequiredTerms) {
    if (-not $ScriptSource.Contains($Term)) { $Missing.Add("event stream checker self term: $Term") }
}

if ($Missing.Count -gt 0) {
    throw "Assets event stream contract missing: $($Missing -join '; ')"
}

Write-Output 'Assets event stream contract passed.'
