$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/domain/settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 13 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
$fields = @("default_provider_routing_policy","stloads_target_state","edi_provider_state","email_provider_state","document_storage_provider_state","tracking_provider_state","webhook_retry_defaults","provider_degraded_mode_behavior","credential_reference_status")
foreach ($field in $fields) { foreach ($source in @($frontend,$domain)) { if ($source -notmatch [regex]::Escape($field)) { throw "Missing integration default marker: $field" } } }
foreach ($marker in @("settings-integration-defaults-form","Save integration defaults","Secret-safe provider policy","never raw secrets","Raw secret")) { if ($frontend -notmatch [regex]::Escape($marker)) { throw "Settings frontend missing integration marker: $marker" } }
foreach ($marker in @('"integration_defaults"',"validate_integration_default_values","contains_raw_secret_value","valid_webhook_retry_defaults","admin_settings_invalid_integration_defaults")) { if ($domain -notmatch [regex]::Escape($marker)) { throw "Settings domain missing integration marker: $marker" } }
foreach ($marker in @("Settings Batch 13 integration defaults route impact","GET /api/admin/settings/integration-defaults","section=integration_defaults","admin_settings_invalid_integration_defaults","raw secrets")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 13 marker: $marker" } }
foreach ($marker in @("Batch 13 Integration Defaults Evidence","GET /api/admin/settings/integration-defaults","admin_settings_invalid_integration_defaults","raw secrets")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 13 marker: $marker" } }
if ($tracker -match "## Settings Batch 13 - Integrations Defaults") { throw "Settings Batch 13 is still present in settings.md after completion." }
Write-Host "Settings Batch 13 integration defaults check passed."
