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
        throw "Missing required Settings Batch 5 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "require_customer_before_load_creation",
    "require_pickup_dropoff_before_rate_selection",
    "require_carrier_compliance_before_assignment",
    "require_documents_before_load_close",
    "dispatch_hold_requires_reason",
    "credit_hold_blocks_new_loads",
    "prevent_duplicate_load_numbers",
    "manual_override_policy",
    "required_references",
    "cancellation_reason_policy",
    "late_pickup_delivery_escalation_rules"
)

foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing load/dispatch rule marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-load-dispatch-rules-form",
    "Save load rules",
    "Affected modules",
    "Safe override",
    "High-impact rule change",
    "reason, expected version, audit"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing load/dispatch marker: $marker"
    }
}

foreach ($marker in @(
    '"business_rules"',
    "validate_business_rule_values",
    "admin_settings_invalid_business_rule",
    "valid_required_references",
    "valid_late_escalation_rules",
    "admin_settings_risky_change_reason_required",
    "downstream_route_impact"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing load/dispatch marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 5 load and dispatch rules route impact",
    "GET /api/admin/settings/business-rules",
    "PATCH /api/admin/settings",
    "section=business_rules",
    "admin_settings_invalid_business_rule",
    "loads, dispatch, rates, documents, and closeout"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 5 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 5 Load And Dispatch Rules Evidence",
    "business_rules",
    "GET /api/admin/settings/business-rules",
    "admin_settings_invalid_business_rule",
    "loads, dispatch, rates, documents, and closeout"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 5 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 5 - Load And Dispatch Rules") {
    throw "Settings Batch 5 is still present in settings.md after completion."
}

Write-Host "Settings Batch 5 load and dispatch rules check passed."
