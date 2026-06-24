$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "settings.md",
    "apiroutes.md",
    "docs/settings-scope-freeze.md",
    "frontend/src/pages/settings.rs",
    "backend/src/domain/settings.rs"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) {
        throw "Missing required Settings Batch 9 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "reply_to_email",
    "assignment_notifications",
    "compliance_alerts",
    "customer_status_updates",
    "late_pickup_delivery_alerts",
    "missing_document_alerts",
    "invoice_payment_alerts",
    "audit_export_alerts",
    "security_admin_alerts",
    "suppression_windows",
    "escalation_owner_defaults",
    "digest_frequency"
)

foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing notification preference marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-notification-preferences-form",
    "Save notification preferences",
    "No hidden sends",
    "Preview only",
    "Test notifications stay unavailable"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing notification marker: $marker"
    }
}

foreach ($marker in @(
    "validate_notification_preference_values",
    "valid_suppression_windows",
    "valid_escalation_owner_defaults",
    "admin_settings_invalid_notification_preferences"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing notification marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 9 notification preferences route impact",
    "GET /api/admin/settings/notification-preferences",
    "PATCH /api/admin/settings",
    "section=notification_preferences",
    "admin_settings_invalid_notification_preferences",
    "no hidden sends"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 9 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 9 Notification Preferences Evidence",
    "GET /api/admin/settings/notification-preferences",
    "admin_settings_invalid_notification_preferences",
    "suppression windows",
    "no hidden test sends"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 9 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 9 - Notification Preferences") {
    throw "Settings Batch 9 is still present in settings.md after completion."
}

Write-Host "Settings Batch 9 notification preferences check passed."
