Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param([string]$Path, [string]$Needle, [string]$Label)
    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0222_customer_facility_appointment_scheduling.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$apiRoutes = 'apiroutes.md'
$featureDoc = 'docs/customers-facility-appointment-scheduling.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $apiRoutes, $featureDoc, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required artifact: $path" }
}

foreach ($needle in @(
    '/:id/facility-appointment-scheduling',
    'get_customer_facility_appointment_scheduling',
    'put_customer_facility_appointment_scheduling',
    'CustomerFacilityAppointmentSchedulingRecord',
    'CustomerFacilityAppointmentSchedulingRequest',
    'CustomerFacilityAppointmentSchedulingResponse',
    'validate_customer_facility_appointment_scheduling_request',
    'fetch_customer_facility_appointment_scheduling',
    'replace_customer_facility_appointment_scheduling',
    'redact_customer_facility_appointment_scheduling',
    'write_customer_facility_appointment_scheduling_audit',
    'customer_facility_appointment_scheduling_audit_event',
    'customer_facility_appointment_scheduling_update',
    'customer_facility_appointment_scheduling_query_failed',
    'customer_facility_appointment_scheduling_update_failed',
    'customer_facility_appointment_scheduling_audit_failed',
    'missing_customer_facility_scheduling_provider',
    'invalid_customer_facility_scheduling_credentials_reference',
    'invalid_customer_facility_scheduling_rules',
    'customer_facility_scheduling_credentials_redacted',
    'scheduling_provider',
    'credentials_reference',
    'scheduling_rules',
    'enabled',
    'links_to_loads',
    'links_to_tracking',
    'last_failure_reason'
)) { Assert-Contains $backend $needle 'backend facility appointment scheduling contract' }

foreach ($needle in @(
    'create table if not exists customer_facility_appointment_scheduling',
    'scheduling_provider text not null',
    'credentials_reference text',
    'scheduling_rules jsonb not null default',
    'enabled boolean not null default false',
    'links_to_loads boolean not null default true',
    'links_to_tracking boolean not null default true',
    'last_failure_reason text',
    'customer_facility_appointment_scheduling_provider_check',
    'customer_facility_appointment_scheduling_credentials_safe',
    'idx_customer_facility_appointment_scheduling_customer',
    'idx_customer_facility_appointment_scheduling_enabled'
)) { Assert-Contains $migration $needle 'migration facility appointment scheduling contract' }

foreach ($needle in @(
    'facility_appointment_scheduling',
    'CustomerFacilityAppointmentSchedulingRecord',
    'customer_facility_appointment_scheduling_table_rows',
    'Facility Scheduling',
    'customer_facility_appointment_scheduling_state_label',
    'customer_facility_appointment_scheduling_update_failed'
)) { Assert-Contains $frontend $needle 'frontend facility appointment scheduling contract' }

foreach ($path in @($routeDocs, $apiRoutes, $featureDoc)) {
    foreach ($needle in @(
        'facility-appointment-scheduling',
        'customer_facility_appointment_scheduling',
        'scheduling provider',
        'credentials reference',
        'scheduling rules',
        'enabled state',
        'Loads',
        'Tracking',
        'scheduling failures',
        'without exposing credentials',
        'customer_facility_appointment_scheduling_update'
    )) { Assert-Contains $path $needle 'documentation facility appointment scheduling contract' }
}

Assert-Contains $rollback '0222_customer_facility_appointment_scheduling.sql' 'rollback classification'
Assert-Contains $manifest '0222_customer_facility_appointment_scheduling.sql' 'migration manifest'

Write-Output 'Customers facility appointment scheduling contract passed.'
