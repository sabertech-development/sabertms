$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","backend/migrations/0298_admin_settings_workspace.sql")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 18 file: $file" } }
$migration = Get-Content -Raw "backend/migrations/0298_admin_settings_workspace.sql"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
foreach ($marker in @("admin_tenant_settings","admin_tenant_settings_audit","version","idempotency_key","company_name")) { if ($migration -notmatch [regex]::Escape($marker)) { throw "Migration missing readiness marker: $marker" } }
foreach ($marker in @("Settings Batch 18 database readiness route impact","SELECT-only readiness","not run by instruction","admin_tenant_settings_audit")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 18 marker: $marker" } }
foreach ($marker in @("Batch 18 Database Readiness And Migration Evidence","SELECT-only readiness","not run by instruction","admin_tenant_settings_audit")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 18 marker: $marker" } }
if ($tracker -match "## Settings Batch 18 - Database Readiness And Migration Evidence") { throw "Settings Batch 18 is still present in settings.md after completion." }
Write-Host "Settings Batch 18 database readiness source check passed."
