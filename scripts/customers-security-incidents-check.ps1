$ErrorActionPreference = "Stop"

function Require-File {
    param([string]$Path)
    if (-not (Test-Path $Path)) {
        throw "Missing required file: $Path"
    }
}

function Require-Token {
    param([string]$Path, [string]$Token)
    $content = Get-Content -Raw $Path
    if (-not $content.Contains($Token)) {
        throw "Missing token '$Token' in $Path"
    }
}

$backend = "backend/src/api/customers.rs"
$frontend = "frontend/src/pages/customers.rs"
$migration = "backend/migrations/0229_customer_security_incidents.sql"
$doc = "docs/customers-security-incidents.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"
$rollback = "docs/migration-rollback-classification.md"
$manifest = "docs/migration-manifest.sha256"

@($backend, $frontend, $migration, $doc, $routeDoc, $apiRoutes, $rollback, $manifest) | ForEach-Object {
    Require-File $_
}

@(
    "/:id/security-incidents",
    "get_customer_security_incidents",
    "put_customer_security_incidents",
    "CustomerSecurityIncidentRecord",
    "CustomerSecurityIncidentRequest",
    "CustomerSecurityIncidentsRequest",
    "CustomerSecurityIncidentsResponse",
    "validate_customer_security_incidents_request",
    "fetch_customer_security_incidents",
    "replace_customer_security_incidents",
    "redact_customer_security_incidents",
    "customer_security_incident_details_allowed",
    "write_customer_security_incidents_audit",
    "customer_security_incidents_audit_event",
    "customer_security_incidents_update",
    "customer_security_incidents_query_failed",
    "customer_security_incidents_update_failed",
    "customer_security_incidents_audit_failed",
    "customer_security_incident_detail_forbidden",
    "missing_customer_security_incident_title",
    "invalid_customer_security_incident_severity",
    "invalid_customer_security_incident_status",
    "duplicate_customer_security_incident_key",
    "too_many_customer_security_incidents",
    "portal_user_ids",
    "api_subscription_ids",
    "audit_event_ids",
    "task_ids",
    "affected_systems",
    "resolution",
    "permission-gate incident details"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "create table if not exists customer_security_incidents",
    "incident_key text not null",
    "owner_user_id uuid",
    "severity text not null",
    "status text not null",
    "affected_systems text[] not null",
    "portal_user_ids uuid[] not null",
    "api_subscription_ids uuid[] not null",
    "audit_event_ids uuid[] not null",
    "task_ids uuid[] not null",
    "resolution text",
    "customer_security_incidents_severity_check",
    "customer_security_incidents_status_check",
    "customer_security_incidents_company_customer_key_uq",
    "customer_security_incidents_customer_idx",
    "customer_security_incidents_owner_idx",
    "customer_security_incidents_status_idx"
) | ForEach-Object { Require-Token $migration $_ }

@(
    "security_incidents",
    "CustomerSecurityIncidentRecord",
    "customer_security_incident_table_rows",
    "Security Incidents",
    "customer_security_incident_details_label",
    "customer_security_incidents_update_failed",
    "portal users",
    "API subscriptions",
    "audit events",
    "tasks",
    "permission-gated",
    "affected systems",
    "resolution"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "security-incidents",
    "customer_security_incidents",
    "owner",
    "severity",
    "affected systems",
    "status",
    "resolution",
    "portal users",
    "API subscriptions",
    "audit events",
    "tasks",
    "permission-gated",
    "customer_security_incidents_update"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Require-Token $rollback "backend/migrations/0229_customer_security_incidents.sql"
Require-Token $manifest "0229_customer_security_incidents.sql"

Write-Host "Customer security incidents checks passed."
