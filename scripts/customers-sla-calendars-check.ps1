$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0183_customer_sla_calendars.sql'
$DocsPath = Join-Path $Root 'docs/customers-sla-calendars.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredBackendTerms = @(
    'GET /api/customers/:id/sla-calendars',
    'PUT /api/customers/:id/sla-calendars',
    'CustomerSlaCalendarRecord',
    'CustomerSlaCalendarRequest',
    'CustomerSlaCalendarsRequest',
    'CustomerSlaCalendarsResponse',
    'validate_customer_sla_calendars_request',
    'fetch_customer_sla_calendars',
    'replace_customer_sla_calendars',
    'validate_customer_sla_calendar_locations',
    'write_customer_sla_calendars_audit',
    'customer_sla_calendars_audit_event',
    'customer_sla_calendars_update',
    'timezone',
    'business_hours',
    'weekend_days',
    'holiday_dates',
    'quiet_hours',
    'emergency_contact_windows',
    'inherits_from_customer',
    'inherited_calendar_id',
    'applies_to_tracking_sla',
    'applies_to_task_sla',
    'applies_to_tender_sla',
    'links_to_tracking_sla',
    'links_to_task_sla',
    'links_to_tender_sla'
)

$RequiredFrontendTerms = @(
    'CustomerSlaCalendarRecord',
    'sla_calendars',
    'SLA Calendars',
    'GET /api/customers/:id/sla-calendars',
    'PUT /api/customers/:id/sla-calendars',
    'missing_customer_sla_calendar_scope',
    'invalid_customer_sla_calendar_scope',
    'missing_customer_sla_calendar_timezone',
    'invalid_customer_sla_calendar_timezone',
    'invalid_customer_sla_business_hours',
    'invalid_customer_sla_weekend_days',
    'invalid_customer_sla_quiet_hours',
    'customer_sla_calendar_location_not_found'
)

$RequiredMigrationTerms = @(
    'customer_sla_calendars',
    'calendar_scope text not null',
    'timezone text not null',
    'business_hours jsonb not null',
    'weekend_days text[] not null',
    'holiday_dates date[] not null',
    'quiet_hours jsonb not null',
    'emergency_contact_windows jsonb not null',
    'inherits_from_customer boolean not null default false',
    'applies_to_tracking_sla boolean not null default true',
    'applies_to_task_sla boolean not null default true',
    'applies_to_tender_sla boolean not null default true',
    'customer_sla_calendars_scope_location_check',
    'customer_sla_calendars_target_check',
    'customer_sla_calendars_company_customer_scope_idx',
    'customer_sla_calendars_company_location_idx'
)

$RequiredDocTerms = @(
    'Customer SLA Calendars',
    'customer-level and location-level calendars',
    'timezone',
    'business_hours',
    'weekend_days',
    'holiday_dates',
    'quiet_hours',
    'emergency_contact_windows',
    'inherits_from_customer',
    'Tracking customer-update SLAs',
    'Tasks business-hours SLA calendars',
    'tender response SLA rules',
    'scripts/customers-sla-calendars-check.ps1'
)

$RequiredRouteTerms = @(
    'GET /api/customers/:id/sla-calendars',
    'PUT /api/customers/:id/sla-calendars',
    'request fields',
    'response fields',
    'permissions',
    'stable errors',
    'audit requirements',
    'route dependencies'
)

$RequiredScriptTerms = @(
    'backend/src/api/customers.rs',
    'frontend/src/pages/customers.rs',
    'backend/migrations/0183_customer_sla_calendars.sql',
    'docs/customers-sla-calendars.md',
    'Customers SLA calendars contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend missing: $Term"
    }
}
foreach ($Term in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend missing: $Term"
    }
}
foreach ($Term in $RequiredMigrationTerms) {
    if ($Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration missing: $Term"
    }
}
foreach ($Term in $RequiredDocTerms) {
    if ($Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs missing: $Term"
    }
}
foreach ($Term in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "route docs missing: $Term"
    }
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes missing: $Term"
    }
}
foreach ($Term in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "script source missing: $Term"
    }
}

if ($Docs.IndexOf('IBM deployment route', [StringComparison]::OrdinalIgnoreCase) -lt 0 -or
    $Docs.IndexOf('STLoads mutation path', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'docs missing no IBM/STLoads statement'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers SLA calendars contract passed.'
