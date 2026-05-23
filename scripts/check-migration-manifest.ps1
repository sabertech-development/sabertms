$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$manifestPath = Join-Path $repoRoot "docs/migration-manifest.sha256"

if (!(Test-Path -LiteralPath $manifestPath)) {
    Write-Error "Missing migration manifest: $manifestPath"
}

$failures = New-Object System.Collections.Generic.List[string]

Get-Content -LiteralPath $manifestPath | ForEach-Object {
    $line = $_.Trim()
    if ($line.Length -eq 0 -or $line.StartsWith("#")) {
        return
    }

    $parts = $line -split "\s+", 2
    if ($parts.Count -ne 2) {
        $failures.Add("Invalid manifest line: $line")
        return
    }

    $expected = $parts[0].ToLowerInvariant()
    $relativePath = $parts[1].Trim()
    $fullPath = Join-Path $repoRoot $relativePath

    if (!(Test-Path -LiteralPath $fullPath)) {
        $failures.Add("Missing migration: $relativePath")
        return
    }

    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $fullPath).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        $failures.Add("Hash mismatch: $relativePath expected $expected actual $actual")
    }
}

if ($failures.Count -gt 0) {
    $failures | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Host "Migration manifest OK"
