param(
    [ValidateSet("operations", "search", "full")]
    [string]$Suite = "operations",

    [int]$ServerTimeoutSeconds = 300,

    [switch]$SkipWarmBuild
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Frontend = Join-Path $Root "frontend"
$TrunkConfig = Join-Path $Frontend "Trunk.toml"

function Require-Command {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Name
    )

    if (!(Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Required command '$Name' was not found. Install the Rust/Leptos frontend toolchain before running Operations smoke."
    }
}

if (!(Test-Path -LiteralPath $TrunkConfig)) {
    throw "Cannot run Operations smoke because frontend/Trunk.toml was not found."
}

Require-Command "trunk"
Require-Command "npx"

if ($ServerTimeoutSeconds -lt 120) {
    throw "ServerTimeoutSeconds must be at least 120 so cold Rust/WASM startup has enough time to become ready."
}

if (!$SkipWarmBuild) {
    Write-Host "Warming Leptos frontend with trunk build before browser smoke..."
    Push-Location $Frontend
    try {
        & trunk build --config Trunk.toml
        if ($LASTEXITCODE -ne 0) {
            throw "trunk build failed before Operations smoke. Fix the frontend build errors, then rerun this command."
        }
    }
    finally {
        Pop-Location
    }
}

$env:PLAYWRIGHT_WEB_SERVER_TIMEOUT_MS = [string]($ServerTimeoutSeconds * 1000)

$playwrightArgs = @("playwright", "test")
switch ($Suite) {
    "operations" {
        $playwrightArgs += "e2e/operations_smoke.spec.ts"
    }
    "search" {
        $playwrightArgs += "e2e/search.spec.ts"
    }
    "full" { }
}

Write-Host "Running $Suite browser smoke with Playwright web server timeout ${ServerTimeoutSeconds}s..."
& npx @playwrightArgs

if ($LASTEXITCODE -ne 0) {
    throw "Operations smoke failed. If the server did not become ready, rerun with a higher -ServerTimeoutSeconds value after confirming trunk build succeeds."
}

Write-Host "Operations smoke completed."
