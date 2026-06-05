$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-communication-preferences.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0173_customer_communication_preferences.sql'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'Customer Communication Preferences',
    'customer_communication_preferences',
    'Preferred channel',
    'Notification rules',
    'Quiet hours',
    'Escalation path',
    'After-hours behavior',
    'Tracking customer update opt-in',
    'Tasks notification opt-in',
    'Inactive and do-not-contact flags',
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences',
    'customer_communication_preferences_update',
    '0173_customer_communication_preferences.sql',
    'no IBM deployment route',
    'no STLoads mutation path'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-communication-preferences.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'create table if not exists customer_communication_preferences',
    'contact_id uuid references customer_contacts(id) on delete set null',
    'preferred_channel text not null default ''email''',
    'notification_rules text[] not null default ''{}''',
    'quiet_hours_start',
    'quiet_hours_end',
    'escalation_path',
    'after_hours_behavior',
    'tracking_updates_enabled',
    'task_notifications_enabled',
    'inactive',
    'do_not_contact',
    'customer_communication_preferences_channel_check'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences',
    'CustomerCommunicationPreferenceRecord',
    'CustomerCommunicationPreferencesRequest',
    'CustomerCommunicationPreferencesResponse',
    'validate_customer_communication_preferences_request',
    'fetch_customer_communication_preferences',
    'replace_customer_communication_preferences',
    'write_customer_communication_preferences_audit',
    'customer_communication_preferences_audit_event',
    'customer_communication_preferences_update',
    'missing_customer_communication_contact',
    'duplicate_customer_communication_contact',
    'invalid_customer_communication_channel',
    'invalid_customer_quiet_hours',
    'invalid_customer_communication_rule',
    'customer_communication_preferences_query_failed',
    'customer_communication_preferences_update_failed',
    'customer_communication_preferences_audit_failed',
    'communication_preferences'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend/src/api/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerCommunicationPreferenceRecord',
    'communication_preferences: Vec<CustomerCommunicationPreferenceRecord>',
    'Communication',
    'customer_communication_preferences_table_rows',
    'customer_communication_restrictions',
    'tracking_updates_enabled',
    'task_notifications_enabled',
    'do_not_contact',
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend/src/pages/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences',
    'docs/customers-communication-preferences.md',
    'scripts/customers-communication-preferences-check.ps1',
    'customer_communication_preferences_update'
)) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences',
    'customer_communication_preferences_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-documentation.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0173_customer_communication_preferences.sql',
    'compensating',
    'customer communication preferences'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/migration-rollback-classification.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-communication-preferences.md',
    'backend/migrations/0173_customer_communication_preferences.sql',
    'frontend/src/pages/customers.rs',
    'Customers communication preferences contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "scripts/customers-communication-preferences-check.ps1: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Host "Missing: $_" }
    throw "Customers communication preferences contract failed with $($Missing.Count) missing item(s)."
}

Write-Host 'Customers communication preferences contract passed.'
