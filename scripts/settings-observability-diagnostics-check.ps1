$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/api/admin_settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 17 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
foreach ($marker in @("Support diagnostics","collapsed","correlation_id","admin_settings_validation_failed","admin_settings_idempotency_conflict","admin_settings_audit_failed")) { if ("$frontend`n$api" -notmatch [regex]::Escape($marker)) { throw "Missing observability marker: $marker" } }
foreach ($marker in @("Settings Batch 17 observability diagnostics route impact","support-safe diagnostics","validation failures","permission denials","correlation-safe")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 17 marker: $marker" } }
foreach ($marker in @("Batch 17 Observability Diagnostics And Support-Safe Errors","support-safe diagnostics","validation failures","permission denials","correlation-safe")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 17 marker: $marker" } }
if ($tracker -match "## Settings Batch 17 - Observability, Diagnostics, And Support-Safe Errors") { throw "Settings Batch 17 is still present in settings.md after completion." }
Write-Host "Settings Batch 17 observability diagnostics check passed."
