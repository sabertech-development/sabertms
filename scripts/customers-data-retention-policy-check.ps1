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
$migration = "backend/migrations/0226_customer_data_retention_policy.sql"
$doc = "docs/customers-data-retention-policy.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"
$rollback = "docs/migration-rollback-classification.md"
$manifest = "docs/migration-manifest.sha256"

@($backend, $frontend, $migration, $doc, $routeDoc, $apiRoutes, $rollback, $manifest) | ForEach-Object {
    Require-File $_
}

@(
    "/:id/data-retention-policy",
    "get_customer_data_retention_policy",
    "put_customer_data_retention_policy",
    "CustomerDataRetentionPolicyRecord",
    "CustomerDataRetentionPolicyRequest",
    "CustomerDataRetentionPolicyResponse",
    "validate_customer_data_retention_policy_request",
    "fetch_customer_data_retention_policy",
    "upsert_customer_data_retention_policy",
    "default_customer_data_retention_policy",
    "customer_data_retention_policy_classifications",
    "customer_data_retention_purge_eligibility",
    "customer_data_retention_legal_hold_overrides",
    "write_customer_data_retention_policy_audit",
    "customer_data_retention_policy_audit_event",
    "customer_data_retention_policy_update",
    "customer_data_retention_policy_query_failed",
    "customer_data_retention_policy_update_failed",
    "customer_data_retention_policy_audit_failed",
    "invalid_customer_data_retention_period",
    "missing_customer_data_retention_category",
    "invalid_customer_data_retention_category",
    "duplicate_customer_data_retention_category",
    "customer_data_retention_legal_hold_override_required",
    "too_many_customer_data_retention_rules",
    "profile",
    "contacts",
    "locations",
    "documents",
    "notes",
    "audit",
    "api_events",
    "portal_users",
    "retention_period_days",
    "legal_hold_override",
    "purge_eligible_after",
    "purge_blocked_reason"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "create table if not exists customer_data_retention_policies",
    "retention_rules jsonb not null default",
    "legal_hold_override boolean not null default false",
    "purge_policy jsonb not null default",
    "customer_data_retention_policies_company_customer_uq",
    "customer_data_retention_policies_legal_hold_idx",
    "jsonb_typeof(retention_rules) = 'object'",
    "jsonb_typeof(purge_policy) = 'object'"
) | ForEach-Object { Require-Token $migration $_ }

@(
    "data_retention_policy",
    "CustomerDataRetentionPolicyRecord",
    "customer_data_retention_policy_table_rows",
    "Data Retention",
    "customer_data_retention_policy_state_label",
    "customer_data_retention_policy_update_failed",
    "retention_period_days",
    "legal_hold_override",
    "purge eligibility",
    "legal hold overrides"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "data-retention-policy",
    "customer_data_retention_policy",
    "profile",
    "contacts",
    "locations",
    "documents",
    "notes",
    "audit",
    "api_events",
    "portal_users",
    "legal hold overrides",
    "purge eligibility",
    "retention periods",
    "customer_data_retention_policy_update"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Require-Token $rollback "backend/migrations/0226_customer_data_retention_policy.sql"
Require-Token $manifest "0226_customer_data_retention_policy.sql"

Write-Host "Customer data retention policy checks passed."
