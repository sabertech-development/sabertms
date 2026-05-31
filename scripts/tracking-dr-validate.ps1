param(
    [string]$DatabaseUrl = $env:DATABASE_URL
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($DatabaseUrl)) {
    throw "DATABASE_URL is required"
}

$checks = @(
    "loads",
    "load_events",
    "tracking_provider_configurations",
    "tracking_geofence_configurations",
    "tracking_customer_visibility_rules",
    "tracking_privacy_consent_policies",
    "tracking_outbox_events",
    "search_audit_log"
)

foreach ($check in $checks) {
    Write-Output "[ ] restore row counts and company scope: $check"
}

Write-Output "RTO target: 4 hours"
Write-Output "RPO target: 15 minutes"
