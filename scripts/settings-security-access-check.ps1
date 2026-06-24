$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/domain/settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 12 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
$fields = @("session_timeout_policy_ref","mfa_requirement_policy_ref","password_policy_ref","support_access_policy","restricted_field_visibility_defaults","export_permission_defaults","audit_export_permission_defaults","break_glass_default_state","ip_device_policy_ref","supported_write_state")
foreach ($field in $fields) { if ($domain -notmatch [regex]::Escape($field)) { throw "Settings domain missing security marker: $field" } }
foreach ($field in $fields[0..8]) { if ($frontend -notmatch [regex]::Escape($field)) { throw "Settings frontend missing security marker: $field" } }
foreach ($marker in @("settings-security-access-defaults-form","Security Admin required","Unsupported writes fail closed","Security Admin-owned policy references")) { if ($frontend -notmatch [regex]::Escape($marker)) { throw "Settings frontend missing security marker: $marker" } }
foreach ($marker in @('"security_access_defaults"',"admin_settings_security_write_unsupported","unsupported_security_admin_owned")) { if ($domain -notmatch [regex]::Escape($marker)) { throw "Settings domain missing security marker: $marker" } }
foreach ($marker in @("Settings Batch 12 security access route impact","GET /api/admin/settings/security-access-defaults","admin_settings_security_write_unsupported","Security Admin")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 12 marker: $marker" } }
foreach ($marker in @("Batch 12 Security And Access Defaults Evidence","GET /api/admin/settings/security-access-defaults","admin_settings_security_write_unsupported","Security Admin")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 12 marker: $marker" } }
if ($tracker -match "## Settings Batch 12 - Security And Access Defaults") { throw "Settings Batch 12 is still present in settings.md after completion." }
Write-Host "Settings Batch 12 security access check passed."
