$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/domain/settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 14 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
$fields = @("module_availability_state","feature_flag_defaults","entitlement_display_state","kill_switch_impact_summary","module_readiness_state","module_owner_approval_state")
foreach ($field in $fields) { foreach ($source in @($frontend,$domain)) { if ($source -notmatch [regex]::Escape($field)) { throw "Missing feature module marker: $field" } } }
foreach ($marker in @("settings-feature-module-defaults-form","Save feature defaults","No hidden gates","frontend-only enablement","rollback policy")) { if ($frontend -notmatch [regex]::Escape($marker)) { throw "Settings frontend missing feature marker: $marker" } }
foreach ($marker in @('"feature_flags"',"validate_feature_default_values","admin_settings_invalid_feature_defaults")) { if ($domain -notmatch [regex]::Escape($marker)) { throw "Settings domain missing feature marker: $marker" } }
foreach ($marker in @("Settings Batch 14 feature module defaults route impact","GET /api/admin/settings/feature-flags","section=feature_flags","admin_settings_invalid_feature_defaults","no hidden plan gates")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 14 marker: $marker" } }
foreach ($marker in @("Batch 14 Features Entitlements And Module Defaults Evidence","GET /api/admin/settings/feature-flags","admin_settings_invalid_feature_defaults","no hidden plan gates")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 14 marker: $marker" } }
if ($tracker -match "## Settings Batch 14 - Features, Entitlements, And Module Defaults") { throw "Settings Batch 14 is still present in settings.md after completion." }
Write-Host "Settings Batch 14 feature module defaults check passed."
