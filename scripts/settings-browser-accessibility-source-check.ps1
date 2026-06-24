$ErrorActionPreference = "Stop"
$requiredFiles = @("settings.md","apiroutes.md","docs/settings-scope-freeze.md","frontend/src/pages/settings.rs")
foreach ($file in $requiredFiles) { if (-not (Test-Path $file)) { throw "Missing required Settings Batch 19 file: $file" } }
$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"
foreach ($marker in @('aria-label','aria-labelledby','role="list"','enterprise-right-inspector','enterprise-submit-bar','enterprise-work-table','disabled=true')) { if ($frontend -notmatch [regex]::Escape($marker)) { throw "Frontend missing accessibility/source marker: $marker" } }
foreach ($marker in @("Settings Batch 19 browser accessibility route impact","source-only accessibility","browser smoke not run by instruction","no overlap source markers")) { if ($routes -notmatch [regex]::Escape($marker)) { throw "apiroutes.md missing Batch 19 marker: $marker" } }
foreach ($marker in @("Batch 19 Browser Smoke Accessibility And Responsive Verification","source-only accessibility","browser smoke not run by instruction","no overlap source markers")) { if ($evidence -notmatch [regex]::Escape($marker)) { throw "Settings evidence missing Batch 19 marker: $marker" } }
if ($tracker -match "## Settings Batch 19 - Browser Smoke, Accessibility, And Responsive Verification") { throw "Settings Batch 19 is still present in settings.md after completion." }
Write-Host "Settings Batch 19 browser accessibility source check passed."
