$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 16 file: $file" } }
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
foreach ($marker in @("Settings Batch 16 import export evidence route impact","settings export evidence","import dry-run","no partial hidden mutations","no approved mutation route")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 16 marker: $marker" } }
foreach ($marker in @("Batch 16 Import Export And Evidence Controls","settings export evidence","import dry-run","no partial hidden mutations","No export/import mutation route is added")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 16 marker: $marker" } }
if ($tracker -match "## Settings Batch 16 - Import, Export, And Evidence Controls") { throw "Settings Batch 16 is still present in settings.md after completion." }
Write-Host "Settings Batch 16 import export evidence check passed."
