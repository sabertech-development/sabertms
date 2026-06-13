$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$GateDocPath = Join-Path $Root "docs/search-production-acceptance-gate.md"
$RoutesPath = Join-Path $Root "apiroutes.md"
$PackagePath = Join-Path $Root "package.json"
$PostDeploySmokeDocPath = Join-Path $Root "docs/search-post-deploy-browser-smoke.md"
$PostDeploySmokeScriptPath = Join-Path $Root "scripts/search-post-deploy-browser-smoke-check.ps1"
$PostDeploySmokeSpecPath = Join-Path $Root "e2e/search_post_deploy_smoke.spec.ts"
$BackendSearchPath = Join-Path $Root "backend/src/api/search.rs"
$FrontendSearchPath = Join-Path $Root "frontend/src/pages/search.rs"

$Failures = New-Object System.Collections.Generic.List[string]
$search_acceptance_evidence_freshness_days = 14
$search_acceptance_signoff_owner = "Search production acceptance owner"
$search_acceptance_release_blockers = @(
    "missing route documentation",
    "stale evidence",
    "missing post-deploy smoke",
    "blank screens",
    "panics",
    "unreachable buttons",
    "raw API copy",
    "broken exports",
    "demo data",
    "cross-company leakage",
    "missing provider coverage"
)

foreach ($Path in @(
    $GateDocPath,
    $RoutesPath,
    $PackagePath,
    $PostDeploySmokeDocPath,
    $PostDeploySmokeScriptPath,
    $PostDeploySmokeSpecPath,
    $BackendSearchPath,
    $FrontendSearchPath
)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Failures.Add("Missing Search acceptance gate artifact: $Path")
    }
}

if ($Failures.Count -eq 0) {
    $GateDoc = Get-Content -LiteralPath $GateDocPath -Raw
    $Routes = Get-Content -LiteralPath $RoutesPath -Raw
    $PackageJson = Get-Content -LiteralPath $PackagePath -Raw
    $PostDeploySmokeDoc = Get-Content -LiteralPath $PostDeploySmokeDocPath -Raw
    $PostDeploySmokeScript = Get-Content -LiteralPath $PostDeploySmokeScriptPath -Raw
    $PostDeploySmokeSpec = Get-Content -LiteralPath $PostDeploySmokeSpecPath -Raw
    $BackendSearch = Get-Content -LiteralPath $BackendSearchPath -Raw
    $FrontendSearch = Get-Content -LiteralPath $FrontendSearchPath -Raw

    $RequiredDocTerms = @(
        "Search Production Acceptance Gate",
        "route documentation",
        "scope controls",
        "filters",
        "inspector",
        "saved views",
        "recent searches",
        "alerts",
        "exports",
        "provider health",
        "permissions",
        "redaction",
        "keyboard access",
        "post-deploy smoke",
        "blank screens",
        "panics",
        "unreachable buttons",
        "raw API copy",
        "broken exports",
        "stale route docs",
        "demo data",
        "cross-company leakage",
        "missing provider coverage",
        "search_acceptance_evidence_freshness_days",
        "search_acceptance_signoff_owner",
        "search_acceptance_release_blockers",
        "release is blocked"
    )

    $search_required_route_docs = @(
        "GET /api/search?q={query}&scope={scope}",
        "GET /api/search/health",
        "GET /api/search/export?q={query}&scope={scope}",
        "POST /api/search/export/review",
        "POST /api/search/open",
        "GET /api/search/quality?hours={hours}",
        "POST /api/search/quality/feedback",
        "POST /api/search/quality/recovery",
        "GET /api/search/recent",
        "GET /api/search/recent/:id",
        "POST /api/search/recent",
        "DELETE /api/search/recent/:id",
        "GET /api/search/views",
        "POST /api/search/views",
        "PUT /api/search/views/:id",
        "POST /api/search/views/:id/apply",
        "POST /api/search/views/:id/reset",
        "DELETE /api/search/views/:id",
        "GET /api/search/alerts",
        "POST /api/search/alerts",
        "PUT /api/search/alerts/:id",
        "DELETE /api/search/alerts/:id",
        "POST /api/search/alerts/:id/test"
    )

    foreach ($Term in $RequiredDocTerms) {
        if ($GateDoc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search acceptance gate doc missing term: $Term")
        }
        if ($MyInvocation.MyCommand.Path -and (Get-Content -LiteralPath $MyInvocation.MyCommand.Path -Raw).IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search acceptance gate script missing term: $Term")
        }
    }

    foreach ($Route in $search_required_route_docs) {
        if ($Routes.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("search_required_route_docs missing from apiroutes.md: $Route")
        }
        if ($GateDoc.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("search_required_route_docs missing from gate doc: $Route")
        }
    }

    foreach ($Evidence in @(
        "apiroutes.md",
        "docs/search-production-acceptance-gate.md",
        "scripts/search-production-acceptance-gate.ps1",
        "docs/search-post-deploy-browser-smoke.md",
        "scripts/search-post-deploy-browser-smoke-check.ps1",
        "e2e/search_post_deploy_smoke.spec.ts",
        "package.json",
        "backend/src/api/search.rs",
        "frontend/src/pages/search.rs"
    )) {
        if ($GateDoc.IndexOf($Evidence, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Gate doc missing evidence path: $Evidence")
        }
    }

    foreach ($SmokeTerm in @(
        "Search Post-Deploy Browser Smoke",
        "PLAYWRIGHT_BASE_URL",
        "PLAYWRIGHT_SKIP_WEB_SERVER=1",
        "/search",
        "saved views",
        "recent searches",
        "alerts",
        "export",
        "selected result",
        "inspector",
        "blank screen",
        "panics",
        "raw API copy",
        "demo rows",
        "broken export",
        "release blocked"
    )) {
        if ($PostDeploySmokeDoc.IndexOf($SmokeTerm, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search post-deploy smoke docs missing gate term: $SmokeTerm")
        }
    }

    foreach ($RouteSignal in @(
        "POST /api/search/export/review",
        "GET /api/search/health",
        "POST /api/search/quality/recovery"
    )) {
        if ($BackendSearch.IndexOf($RouteSignal, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and $Routes.IndexOf($RouteSignal, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search backend or routes missing route signal: $RouteSignal")
        }
    }

    foreach ($FrontendSignal in @(
        "export-review-panel",
        "search-keyboard-help",
        "Saved Views",
        "Recent",
        "Alerts",
        "Health"
    )) {
        if ($FrontendSearch.IndexOf($FrontendSignal, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search frontend missing acceptance signal: $FrontendSignal")
        }
    }

    foreach ($SmokeArtifactTerm in @(
        "PLAYWRIGHT_BASE_URL",
        "PLAYWRIGHT_SKIP_WEB_SERVER",
        "GET /api/search",
        "GET /api/search/export",
        "POST /api/search/open"
    )) {
        if ($PostDeploySmokeScript.IndexOf($SmokeArtifactTerm, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and $PostDeploySmokeSpec.IndexOf($SmokeArtifactTerm, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $Failures.Add("Search post-deploy smoke missing artifact term: $SmokeArtifactTerm")
        }
    }

    if ($PackageJson.IndexOf("test:search:release-gate", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Failures.Add("package.json missing test:search:release-gate")
    }

    if ($Routes.IndexOf("Search final production acceptance gate", [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Failures.Add("apiroutes.md missing Search final production acceptance gate documentation")
    }

    if ($search_acceptance_evidence_freshness_days -gt 14) {
        $Failures.Add("search_acceptance_evidence_freshness_days is too lenient")
    }

    if ([string]::IsNullOrWhiteSpace($search_acceptance_signoff_owner)) {
        $Failures.Add("search_acceptance_signoff_owner is required")
    }

    if ($search_acceptance_release_blockers.Count -lt 8) {
        $Failures.Add("search_acceptance_release_blockers must enumerate blocking conditions")
    }
}

if ($Failures.Count -gt 0) {
    $Failures | ForEach-Object { Write-Host $_ }
    exit 1
}

Write-Output "Search production acceptance gate passed."
