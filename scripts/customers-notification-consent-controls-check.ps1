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
$migration = "backend/migrations/0228_customer_notification_consent_controls.sql"
$doc = "docs/customers-notification-consent-controls.md"
$routeDoc = "docs/customers-route-documentation.md"
$apiRoutes = "apiroutes.md"
$rollback = "docs/migration-rollback-classification.md"
$manifest = "docs/migration-manifest.sha256"

@($backend, $frontend, $migration, $doc, $routeDoc, $apiRoutes, $rollback, $manifest) | ForEach-Object {
    Require-File $_
}

@(
    "/:id/notification-consents",
    "get_customer_notification_consents",
    "put_customer_notification_consents",
    "CustomerNotificationConsentRecord",
    "CustomerNotificationConsentRequest",
    "CustomerNotificationConsentsRequest",
    "CustomerNotificationConsentsResponse",
    "validate_customer_notification_consents_request",
    "fetch_customer_notification_consents",
    "replace_customer_notification_consents",
    "customer_notification_consent_allows_send",
    "customer_notification_consent_channel_supported",
    "write_customer_notification_consents_audit",
    "customer_notification_consents_audit_event",
    "customer_notification_consents_update",
    "customer_notification_consent_missing",
    "customer_notification_consent_revoked",
    "customer_notification_consent_required",
    "customer_notification_consents_query_failed",
    "customer_notification_consents_update_failed",
    "customer_notification_consents_audit_failed",
    "missing_customer_notification_consent_contact",
    "invalid_customer_notification_consent_channel",
    "invalid_customer_notification_consent_state",
    "duplicate_customer_notification_consent",
    "too_many_customer_notification_consents",
    "email",
    "sms",
    "portal",
    "edi",
    "automated",
    "communication_preference_id",
    "consent_state",
    "revoked",
    "prevent sending"
) | ForEach-Object { Require-Token $backend $_ }

@(
    "create table if not exists customer_notification_consents",
    "contact_id uuid",
    "communication_preference_id uuid",
    "notification_channel text not null",
    "consent_state text not null",
    "customer_notification_consents_channel_check",
    "customer_notification_consents_state_check",
    "customer_notification_consents_company_customer_idx",
    "customer_notification_consents_contact_idx",
    "customer_notification_consents_preference_idx"
) | ForEach-Object { Require-Token $migration $_ }

@(
    "notification_consents",
    "CustomerNotificationConsentRecord",
    "customer_notification_consent_table_rows",
    "Notification Consents",
    "customer_notification_consent_state_label",
    "customer_notification_consents_update_failed",
    "email",
    "SMS",
    "portal",
    "EDI",
    "automated notifications",
    "prevent sending"
) | ForEach-Object { Require-Token $frontend $_ }

@(
    "notification-consents",
    "customer_notification_consents",
    "email",
    "SMS",
    "portal",
    "EDI",
    "automated notifications",
    "communication preferences",
    "prevent sending",
    "revoked",
    "customer_notification_consents_update"
) | ForEach-Object {
    Require-Token $doc $_
    Require-Token $routeDoc $_
    Require-Token $apiRoutes $_
}

Require-Token $rollback "backend/migrations/0228_customer_notification_consent_controls.sql"
Require-Token $manifest "0228_customer_notification_consent_controls.sql"

Write-Host "Customer notification consent controls checks passed."
