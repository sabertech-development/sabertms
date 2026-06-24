$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs","backend/src/api/admin_settings.rs","backend/src/domain/settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 15 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
foreach ($marker in @("expected_version: Option<i32>","admin_settings_expected_version_required","admin_settings_version_conflict","changed_fields","audit_id","GET /api/admin/settings/audit","admin_tenant_settings_audit")) { if ("$api`n$domain" -notmatch [regex]::Escape($marker)) { throw "Missing governance backend marker: $marker" } }
foreach ($marker in @("Audit preview","stale","conflict","Last updated actor","Audit reference","Approval state","expected version")) { if ($frontend -notmatch [regex]::Escape($marker)) { throw "Missing governance frontend marker: $marker" } }
foreach ($marker in @("Settings Batch 15 governance audit versioning route impact","GET /api/admin/settings/audit","admin_settings_version_conflict","diff preview","section audit timeline")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 15 marker: $marker" } }
foreach ($marker in @("Batch 15 Governance Audit And Versioning Evidence","admin_settings_version_conflict","section audit timeline","diff preview")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 15 marker: $marker" } }
if ($tracker -match "## Settings Batch 15 - Governance, Audit, And Versioning") { throw "Settings Batch 15 is still present in settings.md after completion." }
Write-Host "Settings Batch 15 governance audit check passed."
