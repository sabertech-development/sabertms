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
        throw "Missing required Settings Batch 6 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "load_prefix",
    "invoice_prefix",
    "carrier_payment_prefix",
    "next_load_number",
    "next_invoice_number",
    "next_carrier_payment_number",
    "customer_reference_format",
    "document_packet_naming_rule",
    "external_identifier_policy",
    "manual_number_permission_policy",
    "duplicate_stale_number_handling"
)

foreach ($field in $fields) {
    if ($domain -notmatch [regex]::Escape($field)) {
        throw "Settings domain missing numbering field: $field"
    }
}

foreach ($field in @(
    "load_prefix",
    "invoice_prefix",
    "carrier_payment_prefix",
    "customer_reference_format",
    "document_packet_naming_rule",
    "external_identifier_policy",
    "manual_number_permission_policy",
    "duplicate_stale_number_handling"
)) {
    if ($frontend -notmatch [regex]::Escape($field)) {
        throw "Settings frontend missing numbering field: $field"
    }
}

foreach ($marker in @(
    "settings-numbering-form",
    "Save numbering",
    "Next value preview",
    "Collision risk",
    "Identifier protection",
    "duplicate/stale handling"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing numbering marker: $marker"
    }
}

foreach ($marker in @(
    "validate_numbering_values",
    "valid_number_prefix",
    "admin_settings_invalid_numbering",
    "next_carrier_payment_number",
    "duplicate_stale_number_handling",
    "admin_settings_risky_change_reason_required"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing numbering marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 6 numbering route impact",
    "GET /api/admin/settings/numbering",
    "PATCH /api/admin/settings",
    "section=numbering",
    "admin_settings_invalid_numbering",
    "duplicate/stale number handling"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 6 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 6 Numbering And Identifiers Evidence",
    "GET /api/admin/settings/numbering",
    "admin_settings_invalid_numbering",
    "duplicate/stale number handling",
    "manual number permission"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 6 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 6 - Numbering And Identifiers") {
    throw "Settings Batch 6 is still present in settings.md after completion."
}

Write-Host "Settings Batch 6 numbering check passed."
