$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-notification-rules.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_notification_rule_store',
    'carrier_notification_rule_recipient_routing',
    'carrier_notification_rule_duplicate_suppression',
    'carrier_notification_rule_event_coverage',
    'carrier_notification_rule_audit'
)

$sourceTerms = @(
    'CarrierNotificationRulePolicy',
    'CarrierNotificationRule',
    'carrier_notification_rule_policies',
    'carrier_notification_rule_rows',
    'carrier_notification_rule_suppresses_duplicate',
    'rule_key',
    'event_type',
    'recipient_role',
    'routing_target',
    'active',
    'suppression_key',
    'last_notification_state',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_notification_rules_contract_routes_suppresses_and_audits'
) + $controls

$docTerms = @(
    'Carrier Notification Rules',
    'Support notifications for insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold',
    'Route notifications by owner, compliance user, accounting user, or dispatcher',
    'Suppress duplicate active notifications',
    'Audit notification generation',
    'carrier_notification_rule_update_failed',
    'carrier_notification_rule_recipient_missing',
    'carrier_notification_rule_duplicate_suppressed',
    'carrier_notification_rule_event_unsupported',
    'carrier_notification_rule_audit_failed',
    'scripts/carriers-notification-rules-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier notification rules are documented in `docs/carriers-notification-rules.md`',
    'scripts/carriers-notification-rules-check.ps1',
    'CarrierNotificationRulePolicy',
    'carrier_notification_rule_policies',
    'Support notifications for insurance expiring, compliance hold, onboarding blocker, assignment eligibility failure, poor tracking, claim update, document request, and payment hold',
    'Route notifications by owner, compliance user, accounting user, or dispatcher',
    'Suppress duplicate active notifications',
    'Audit notification generation'
) + $controls

$carrierRoutes = @(
    '/carriers','/carriers/:carrier_id','/carriers/:carrier_id/performance',
    'GET /api/carriers','GET /api/carriers/export','POST /api/carriers','POST /api/carriers/import','POST /api/carriers/import/validate',
    'GET /api/carriers/:id','PATCH /api/carriers/:id','GET /api/carriers/:id/contacts','POST /api/carriers/:id/contacts','PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents','POST /api/carriers/:id/documents','GET /api/carriers/:id/compliance','PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance','PUT /api/carriers/:id/insurance','GET /api/carriers/:id/authority','PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes','POST /api/carriers/:id/lanes','PATCH /api/carriers/:id/lanes/:lane_id','GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates','PUT /api/carriers/:id/rates','GET /api/carriers/:id/packet','PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding','POST /api/carriers/:id/onboarding/actions','GET /api/carriers/:id/approval','POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block','POST /api/carriers/:id/block','POST /api/carriers/:id/block/restore','POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history','GET /api/carriers/:id/tender-history','GET /api/carriers/:id/communication-history','GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks','GET /api/carriers/:id/duplicate-candidates','POST /api/carriers/:id/duplicate-review','POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents','PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier notification rule source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier notification rule documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier notification rule route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier notification rules are documented[\s\S]*?This notification rules pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier notification rule route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier notification rule route inventory entry: $route" } }

Write-Output "Carriers notification rules contract passed; route_count=$($carrierRoutes.Count)"
