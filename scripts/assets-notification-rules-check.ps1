$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RoutesPath = Join-Path $Root 'apiroutes.md'
$DocsPath = Join-Path $Root 'docs/assets-notification-rules.md'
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
    'Asset notification rules',
    'Support notifications for maintenance due, compliance expiring, assignment conflict, telematics failure, inspection failure, damage report, theft status, and hold release.',
    'Route notifications by owner, terminal, asset type, and severity.',
    'Suppress duplicate active notifications.',
    'Audit notification generation.',
    'GET /api/assets/:id',
    'Notifications',
    'AssetNotificationRulesResponse',
    'AssetNotificationRule',
    'AssetNotificationCandidate',
    'AssetNotificationAuditSummary',
    'asset_notification_rules_response',
    'asset_notification_candidates',
    'asset_notification_deduped',
    'asset_notification_detail_rows',
    'asset_notification_generation_evaluated',
    'ASSET_DETAIL_NOTIFICATION_LIMIT',
    'suppressed_duplicate_count',
    'route_target',
    'owner_group',
    'terminal',
    'asset_type',
    'severity',
    'docs/assets-notification-rules.md',
    'scripts/assets-notification-rules-check.ps1',
    'asset_notification_rules_contract_routes_dedupes_and_audits'
)

$FrontendTerms = @(
    'Notifications',
    'AssetNotificationRulesResponse',
    'AssetNotificationRule',
    'AssetNotificationCandidate',
    'AssetNotificationAuditSummary',
    'asset_notification_detail_rows',
    'owner:',
    'terminal:',
    'asset type:',
    'route:',
    'source:',
    'Duplicate suppression'
)

$Missing = New-Object System.Collections.Generic.List[string]

foreach ($Term in $RequiredTerms) {
    if (-not $Docs.Contains($Term)) { $Missing.Add("notification rules docs term: $Term") }
    if (-not $Routes.Contains($Term)) { $Missing.Add("apiroutes notification rules term: $Term") }
    if (-not $RouteDocs.Contains($Term)) { $Missing.Add("route docs notification rules term: $Term") }
    if (-not $Criteria.Contains($Term)) { $Missing.Add("acceptance criteria notification rules term: $Term") }
}

foreach ($Term in $FrontendTerms) {
    if (-not $Frontend.Contains($Term)) { $Missing.Add("frontend notification rules term: $Term") }
}

foreach ($Term in @('asset notification rules', 'docs/assets-notification-rules.md', 'scripts/assets-notification-rules-check.ps1')) {
    if (-not $Backend.Contains($Term)) { $Missing.Add("backend acceptance notification rules term: $Term") }
}

foreach ($Term in $RequiredTerms) {
    if (-not $ScriptSource.Contains($Term)) { $Missing.Add("notification rules checker self term: $Term") }
}

if ($Missing.Count -gt 0) {
    throw "Assets notification rules contract missing: $($Missing -join '; ')"
}

Write-Output 'Assets notification rules contract passed.'
