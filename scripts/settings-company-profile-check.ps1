$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "settings.md",
    "apiroutes.md",
    "docs/settings-scope-freeze.md",
    "frontend/src/pages/settings.rs",
    "backend/src/domain/settings.rs",
    "backend/src/api/admin_settings.rs"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) {
        throw "Missing required Settings Batch 3 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

foreach ($field in @(
    "legal_name",
    "display_name",
    "dba_name",
    "mc_number",
    "dot_number",
    "tax_id_redaction_state",
    "main_address",
    "billing_address",
    "operations_email",
    "support_email",
    "remittance_email",
    "main_phone",
    "website",
    "logo_branding_ref",
    "default_company_timezone"
)) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing company profile field marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-company-profile-form",
    "Save company profile",
    "Audit preview",
    "expected version",
    "Tax ID redaction state",
    "Raw tax identifiers are never displayed"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing company profile marker: $marker"
    }
}

foreach ($marker in @(
    "validate_company_profile_values",
    "admin_settings_invalid_company_profile",
    "admin_settings_risky_change_reason_required",
    "valid_email",
    "valid_phone",
    "valid_url",
    "valid_mc_number",
    "valid_dot_number",
    "valid_address_value",
    'key.contains("tax_id")'
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing company profile validation/redaction marker: $marker"
    }
}

foreach ($marker in @(
    "expected_version: Option<i32>",
    "admin_settings_expected_version_required",
    "admin_settings_version_conflict",
    '"expected_version": request.expected_version'
)) {
    if ($api -notmatch [regex]::Escape($marker)) {
        throw "Settings API missing expected-version guard marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 3 company profile route impact",
    "GET /api/admin/settings/company-profile",
    "PATCH /api/admin/settings",
    "expected-version guard",
    "admin_settings_invalid_company_profile",
    "tax identifier redaction state"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 3 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 3 Company Profile Evidence",
    "company profile form",
    "tax identifier redaction state",
    "expected-version guard",
    "admin_settings_invalid_company_profile"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 3 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 3 - Company Profile") {
    throw "Settings Batch 3 is still present in settings.md after completion."
}

Write-Host "Settings Batch 3 company profile check passed."
