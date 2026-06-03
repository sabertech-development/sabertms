$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$migrationsRoot = Join-Path $repoRoot "backend/migrations"
$classificationPath = Join-Path $repoRoot "docs/migration-rollback-classification.md"
$routeDocsPath = Join-Path $repoRoot "apiroutes.md"

if (!(Test-Path -LiteralPath $classificationPath)) {
    Write-Error "Missing migration rollback classification document: $classificationPath"
}

if (!(Test-Path -LiteralPath $migrationsRoot)) {
    Write-Error "Missing migrations directory: $migrationsRoot"
}

if (!(Test-Path -LiteralPath $routeDocsPath)) {
    Write-Error "Missing API route documentation: $routeDocsPath"
}

$classificationText = Get-Content -LiteralPath $classificationPath -Raw
$routeDocsText = Get-Content -LiteralPath $routeDocsPath -Raw
$failures = New-Object System.Collections.Generic.List[string]
$allowedClasses = @("reversible", "compensating", "forward-only")
$restrictedTerms = @(
    "credential=",
    "password=",
    "authorization header value",
    "database url value",
    "raw provider payload body",
    "private note text",
    "margin amount",
    "cost amount",
    "session cookie value",
    "bearer token"
)

foreach ($required in @(
    "Classification Rules",
    "Release Gate",
    "Required Verification",
    "powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1",
    "powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1",
    "reversible",
    "compensating",
    "forward-only",
    "restore-point evidence",
    "tested recovery path"
)) {
    if (!$classificationText.Contains($required)) {
        $failures.Add("Missing required classification document text: $required")
    }
}

foreach ($term in $restrictedTerms) {
    if ($classificationText.ToLowerInvariant().Contains($term)) {
        $failures.Add("Classification document contains restricted evidence term: $term")
    }
}

$rowsByMigration = @{}
$classificationText -split "`r?`n" | ForEach-Object {
    $line = $_.Trim()
    if (!$line.StartsWith("| backend/migrations/")) {
        return
    }

    $parts = $line.Trim("|").Split("|") | ForEach-Object { $_.Trim() }
    if ($parts.Count -ne 4) {
        $failures.Add("Invalid classification row shape: $line")
        return
    }

    $migration = $parts[0]
    $classification = $parts[1]
    $restorePoint = $parts[2]
    $recoveryPath = $parts[3]

    if ($rowsByMigration.ContainsKey($migration)) {
        $failures.Add("Duplicate migration classification row: $migration")
        return
    }

    if (!($allowedClasses -contains $classification)) {
        $failures.Add("Invalid rollback classification for ${migration}: $classification")
    }

    if ($restorePoint.Length -lt 12 -or !$restorePoint.ToLowerInvariant().Contains("required") -and !$restorePoint.ToLowerInvariant().Contains("recommended")) {
        $failures.Add("Missing restore point requirement for ${migration}: $restorePoint")
    }

    $recoveryLower = $recoveryPath.ToLowerInvariant()
    if ($recoveryPath.Length -lt 40 -or !($recoveryLower.Contains("rollback") -or $recoveryLower.Contains("restore") -or $recoveryLower.Contains("forward fix") -or $recoveryLower.Contains("forward-fix") -or $recoveryLower.Contains("drop only") -or $recoveryLower.Contains("compatible app") -or $recoveryLower.Contains("reset safely") -or $recoveryLower.Contains("regenerate safely") -or $recoveryLower.Contains("preserve"))) {
        $failures.Add("Missing tested recovery path for ${migration}: $recoveryPath")
    }

    if ($classification -eq "forward-only" -and !$recoveryLower.Contains("verified backup")) {
        $failures.Add("Forward-only migration lacks verified backup language: $migration")
    }

    if ($classification -eq "compensating" -and !($recoveryLower.Contains("compatible app") -or $recoveryLower.Contains("forward fix") -or $recoveryLower.Contains("forward-fix") -or $recoveryLower.Contains("preserve"))) {
        $failures.Add("Compensating migration lacks compatible app, forward fix, or preservation evidence: $migration")
    }

    $rowsByMigration[$migration] = $true
}

$migrationFiles = Get-ChildItem -LiteralPath $migrationsRoot -Filter "*.sql" | Sort-Object Name
foreach ($migrationFile in $migrationFiles) {
    $relativePath = "backend/migrations/$($migrationFile.Name)"
    if (!$rowsByMigration.ContainsKey($relativePath)) {
        $failures.Add("Missing rollback classification for migration: $relativePath")
    }
}

foreach ($migration in $rowsByMigration.Keys) {
    $fullPath = Join-Path $repoRoot $migration
    if (!(Test-Path -LiteralPath $fullPath)) {
        $failures.Add("Rollback classification references missing migration: $migration")
    }
}

if (!$routeDocsText.Contains("Operations migration rollback classification")) {
    $failures.Add("apiroutes.md does not document Operations migration rollback classification")
}

if (!$routeDocsText.Contains("scripts/check-migration-rollback-classification.ps1")) {
    $failures.Add("apiroutes.md does not document migration rollback classification script")
}

if ($failures.Count -gt 0) {
    $failures | ForEach-Object { Write-Host $_ }
    exit 1
}

Write-Host "Migration rollback classification OK"
