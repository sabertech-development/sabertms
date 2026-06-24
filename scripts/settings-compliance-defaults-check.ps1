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
        throw "Missing required Settings Batch 10 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "require_compliant_carrier_before_tender",
    "insurance_expiration_warning_days",
    "authority_status_warning_rules",
    "document_retention_defaults",
    "legal_hold_default_behavior",
    "purge_blocked_by_default",
    "restricted_commodity_policy",
    "hazmat_policy",
    "audit_retention_policy_ref",
    "evidence_retention_class"
)

foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing compliance default marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-compliance-defaults-form",
    "Save compliance defaults",
    "Compliance approval",
    "fail closed",
    "restricted values"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing compliance marker: $marker"
    }
}

foreach ($marker in @(
    '"compliance_defaults"',
    "validate_compliance_default_values",
    "admin_settings_invalid_compliance_defaults",
    "valid_policy_ref"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing compliance marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 10 compliance defaults route impact",
    "GET /api/admin/settings/compliance-defaults",
    "PATCH /api/admin/settings",
    "section=compliance_defaults",
    "admin_settings_invalid_compliance_defaults",
    "fail closed"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 10 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 10 Compliance Defaults Evidence",
    "GET /api/admin/settings/compliance-defaults",
    "admin_settings_invalid_compliance_defaults",
    "fail closed",
    "hazmat policy"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 10 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 10 - Compliance Defaults") {
    throw "Settings Batch 10 is still present in settings.md after completion."
}

Write-Host "Settings Batch 10 compliance defaults check passed."
