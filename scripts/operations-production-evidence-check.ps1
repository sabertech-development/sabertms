$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$indexPath = Join-Path $repoRoot "docs/operations-production-evidence-index.md"
$routeDocsPath = Join-Path $repoRoot "apiroutes.md"

if (!(Test-Path -LiteralPath $indexPath)) {
    Write-Error "Missing Operations production evidence index: $indexPath"
}

if (!(Test-Path -LiteralPath $routeDocsPath)) {
    Write-Error "Missing API route documentation: $routeDocsPath"
}

$index = Get-Content -LiteralPath $indexPath -Raw
$routeDocs = Get-Content -LiteralPath $routeDocsPath -Raw
$failures = New-Object System.Collections.Generic.List[string]

$requiredColumns = @(
    "Evidence Area",
    "Artifact",
    "Owner",
    "Cadence",
    "Last Verified Date",
    "Command Or Script",
    "Route Impact",
    "Release Blocker Status"
)

$requiredEvidenceAreas = @(
    "readiness review",
    "smoke tests",
    "post-deploy smoke",
    "live Code Engine log review",
    "live browser-console Operations check",
    "disaster recovery",
    "recovery drills",
    "incident response",
    "visual contract",
    "accessibility",
    "performance",
    "Code Engine rollback",
    "migration manifest",
    "migration rollback classification",
    "Operations migration dry-run evidence",
    "permission regression",
    "exports governance",
    "production configuration",
    "customer-safe degradation copy",
    "accepted Operations release gaps",
    "deploy evidence"
)

$requiredArtifacts = @(
    "docs/operations-production-readiness-review.md",
    "docs/operations-production-smoke-tests.md",
    "docs/operations-post-deploy-browser-smoke.md",
    "docs/operations-code-engine-log-review.md",
    "docs/operations-live-browser-console-check.md",
    "docs/operations-disaster-recovery-validation.md",
    "docs/operations-recovery-drill-evidence.md",
    "docs/operations-incident-response-runbook.md",
    "docs/operations-visual-contract.md",
    "docs/operations-browser-accessibility-gates.md",
    "docs/operations-performance-budgets.md",
    "docs/operations-code-engine-rollback-runbook.md",
    "docs/migration-manifest.sha256",
    "docs/migration-rollback-classification.md",
    "docs/operations-migration-dry-run-evidence.md",
    "docs/operations-permission-regression-matrix.md",
    "docs/operations-production-configuration-validation.md",
    "docs/operations-customer-safe-degradation-copy.md",
    "apiroutes.md"
)

$requiredCommands = @(
    "scripts/operations-production-evidence-check.ps1",
    "scripts/operations-production-readiness-check.ps1",
    "scripts/operations-production-smoke-check.ps1",
    "scripts/operations-local-smoke.ps1",
    "scripts/operations-post-deploy-browser-smoke-check.ps1",
    "scripts/operations-code-engine-log-review-check.ps1",
    "scripts/operations-live-browser-console-check.ps1",
    "scripts/operations-disaster-recovery-check.ps1",
    "scripts/operations-recovery-drill-check.ps1",
    "scripts/operations-incident-runbook-check.ps1",
    "scripts/operations-browser-accessibility-check.ps1",
    "scripts/operations-performance-budget-check.ps1",
    "scripts/operations-code-engine-rollback-check.ps1",
    "scripts/check-migration-manifest.ps1",
    "scripts/check-migration-rollback-classification.ps1",
    "scripts/operations-migration-dry-run-check.ps1",
    "scripts/operations-permission-regression-check.ps1",
    "scripts/operations-production-configuration-check.ps1",
    "npm run test:e2e:search",
    "npm run test:e2e:operations",
    "npm run test:e2e:operations:cold",
    "npm run test:e2e:post-deploy:operations",
    "cargo test --workspace",
    "npm run test:e2e"
)

$requiredRoutes = @(
    "/operations",
    "/search",
    "/dashboard",
    "/loads",
    "/tasks",
    "/load-boards",
    "/tracking",
    "/edi",
    "/documents",
    "/document-templates",
    "GET /api/operations/command-center",
    "GET /api/operations/observability",
    "GET /api/operations/audit",
    "GET /api/operations/activity",
    "POST /api/operations/exports"
)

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

foreach ($column in $requiredColumns) {
    if (!$index.Contains($column)) {
        $failures.Add("Missing evidence index column: $column")
    }
}

foreach ($area in $requiredEvidenceAreas) {
    if (!$index.Contains("| $area |")) {
        $failures.Add("Missing evidence area: $area")
    }
}

foreach ($artifact in $requiredArtifacts) {
    if (!$index.Contains($artifact)) {
        $failures.Add("Missing evidence artifact link: $artifact")
    }

    $fullArtifactPath = Join-Path $repoRoot $artifact
    if (!(Test-Path -LiteralPath $fullArtifactPath)) {
        $failures.Add("Evidence artifact does not exist: $artifact")
    }
}

foreach ($command in $requiredCommands) {
    if (!$index.Contains($command)) {
        $failures.Add("Missing evidence command or script: $command")
    }
}

foreach ($route in $requiredRoutes) {
    if (!$index.Contains($route)) {
        $failures.Add("Missing route impact entry: $route")
    }
}

foreach ($term in $restrictedTerms) {
    if ($index.ToLowerInvariant().Contains($term)) {
        $failures.Add("Evidence index contains restricted evidence term: $term")
    }
}

$requiredAcceptedGapTerms = @(
    "Accepted Operations Release Gaps",
    "owner, reason, user impact, risk level, mitigation, follow-up target, and approval",
    "release is blocked when any accepted gap lacks owner, mitigation, or approval",
    "unsupported export formats",
    "admin-only subroutes not surfaced in the panel",
    "none accepted for current evidence package"
)

foreach ($term in $requiredAcceptedGapTerms) {
    if (!$index.Contains($term)) {
        $failures.Add("Missing accepted Operations release gaps term: $term")
    }
}

foreach ($requiredRouteDoc in @(
    "Operations production evidence index",
    "docs/operations-production-evidence-index.md",
    "scripts/operations-production-evidence-check.ps1",
    "accepted Operations release gaps",
    "GET /api/operations/command-center",
    "GET /api/operations/observability",
    "POST /api/operations/exports"
)) {
    if (!$routeDocs.Contains($requiredRouteDoc)) {
        $failures.Add("apiroutes.md missing production evidence index documentation: $requiredRouteDoc")
    }
}

$requiredEvidenceIndex = ($index -split "## Accepted Operations Release Gaps")[0]
$rows = $requiredEvidenceIndex -split "`r?`n" | Where-Object { $_.StartsWith("| ") -and $_ -notmatch "\| ---" -and $_ -notmatch "Evidence Area" }
foreach ($row in $rows) {
    $columns = $row.Trim("|").Split("|") | ForEach-Object { $_.Trim() }
    if ($columns.Count -ne 8) {
        $failures.Add("Invalid evidence row shape: $row")
        continue
    }

    if ($columns[2].Length -eq 0 -or $columns[3].Length -eq 0 -or $columns[4].Length -eq 0 -or $columns[5].Length -eq 0 -or $columns[6].Length -eq 0 -or $columns[7].Length -eq 0) {
        $failures.Add("Evidence row has empty required field: $row")
    }

    if (!$columns[7].ToLowerInvariant().Contains("blocker")) {
        $failures.Add("Evidence row lacks blocker status: $row")
    }
}

if ($failures.Count -gt 0) {
    $failures | ForEach-Object { Write-Host $_ }
    exit 1
}

Write-Host "Operations production evidence index OK"
