$ErrorActionPreference = "Stop"

$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/domain/settings.rs")
foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) { throw "Missing required Settings Batch 11 file: $file" }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "default_invoice_terms",
    "default_fuel_surcharge_policy_ref",
    "default_accessorial_billing_policy",
    "margin_visibility_rule",
    "cost_visibility_rule",
    "credit_hold_policy",
    "billing_closeout_requirements",
    "settlement_payment_approval_defaults",
    "currency_rounding_policy",
    "tax_fee_handling_policy_ref"
)
foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) { throw "Missing finance defaults marker: $field" }
    }
}

foreach ($marker in @("settings-finance-defaults-form","Save finance defaults","Restricted finance change","Redacted without finance permission","finance/admin permission")) {
    if ($frontend -notmatch [regex]::Escape($marker)) { throw "Settings frontend missing finance marker: $marker" }
}
foreach ($marker in @('"finance_defaults"',"validate_finance_default_values","admin_settings_invalid_finance_defaults","valid_currency_rounding_policy","valid_billing_closeout_requirements")) {
    if ($domain -notmatch [regex]::Escape($marker)) { throw "Settings domain missing finance marker: $marker" }
}
foreach ($marker in @("Settings Batch 11 finance defaults route impact","GET /api/admin/settings/finance-defaults","PATCH /api/admin/settings","section=finance_defaults","admin_settings_invalid_finance_defaults","restricted cost and margin")) {
    if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 11 marker: $marker" }
}
foreach ($marker in @("Batch 11 Finance Defaults Evidence","GET /api/admin/settings/finance-defaults","admin_settings_invalid_finance_defaults","restricted cost and margin")) {
    if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 11 marker: $marker" }
}
if ($tracker -match "## Settings Batch 11 - Finance Defaults") {
    throw "Settings Batch 11 is still present in settings.md after completion."
}

Write-Host "Settings Batch 11 finance defaults check passed."
