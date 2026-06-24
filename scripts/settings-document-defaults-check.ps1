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
        throw "Missing required Settings Batch 8 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "rate_confirmation_template",
    "invoice_template",
    "bol_template",
    "carrier_packet_template",
    "customer_packet_template",
    "default_page_size",
    "signature_requirements",
    "required_document_checklist_by_load_type",
    "auto_generate_packet_policy",
    "document_retention_class",
    "restricted_document_visibility_defaults"
)

foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing document default marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-document-defaults-form",
    "Save document defaults",
    "Document impact",
    "restricted visibility",
    "downstream document evidence"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing document defaults marker: $marker"
    }
}

foreach ($marker in @(
    "validate_document_default_values",
    "valid_document_checklist",
    "admin_settings_invalid_document_defaults",
    "restricted_document_visibility_defaults"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing document defaults marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 8 document defaults route impact",
    "GET /api/admin/settings/document-defaults",
    "PATCH /api/admin/settings",
    "section=document_defaults",
    "admin_settings_invalid_document_defaults",
    "restricted document visibility"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 8 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 8 Document Defaults Evidence",
    "GET /api/admin/settings/document-defaults",
    "admin_settings_invalid_document_defaults",
    "restricted document visibility",
    "required document checklist"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 8 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 8 - Document Defaults") {
    throw "Settings Batch 8 is still present in settings.md after completion."
}

Write-Host "Settings Batch 8 document defaults check passed."
