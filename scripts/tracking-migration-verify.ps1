param(
    [Parameter(Mandatory = $true)]
    [string]$DatabaseUrl,

    [string]$Psql = "psql"
)

$ErrorActionPreference = "Stop"

$requiredIndexes = @(
    "loads_tracking_company_status_updated_idx",
    "loads_tracking_company_customer_updated_idx",
    "loads_tracking_company_owner_updated_idx",
    "loads_tracking_company_origin_updated_idx",
    "loads_tracking_company_destination_updated_idx",
    "loads_tracking_stloads_visibility_idx",
    "load_events_tracking_company_load_event_idx",
    "load_events_tracking_last_update_idx",
    "load_events_tracking_eta_idx",
    "load_events_tracking_check_call_due_idx",
    "load_events_tracking_gps_status_idx",
    "load_events_tracking_no_gps_idx",
    "load_events_tracking_driver_idx",
    "load_events_tracking_carrier_idx",
    "load_events_tracking_active_idx",
    "load_events_tracking_stale_idx",
    "load_events_tracking_late_risk_idx",
    "load_appointments_tracking_pickup_idx",
    "load_appointments_tracking_delivery_idx",
    "load_exceptions_tracking_state_idx",
    "load_exceptions_tracking_escalated_idx"
)

$indexList = & $Psql $DatabaseUrl -Atc "select indexname from pg_indexes where schemaname = current_schema();"
if ($LASTEXITCODE -ne 0) {
    throw "Unable to read PostgreSQL indexes for tracking migration verification."
}

$missing = $requiredIndexes | Where-Object { $indexList -notcontains $_ }
if ($missing.Count -gt 0) {
    throw "Tracking migration verification failed. Missing indexes: $($missing -join ', ')"
}

$tenantPredicates = & $Psql $DatabaseUrl -Atc "select count(*) from pg_indexes where schemaname = current_schema() and indexname like 'loads_tracking_%' and indexdef ilike '%company_name%';"
if ($LASTEXITCODE -ne 0 -or [int]$tenantPredicates -lt 6) {
    throw "Tracking migration verification failed. company-scoped load indexes are incomplete."
}

Write-Output "Tracking migration verification passed for 0079_tracking_query_indexes.sql."
