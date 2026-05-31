param(
    [switch]$SkipCargo
)

$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "docs/tracking-production-readiness-review.md",
    "docs/tracking-smoke-tests.md",
    "docs/tracking-governance-security.md",
    "docs/tracking-operator-readiness.md",
    "docs/tracking-migration-rollback-plan.md",
    "docs/tracking-observability.md",
    "docs/tracking-runbook.md",
    "docs/tracking-operator-sops.md",
    "apiroutes.md"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path -LiteralPath $file)) {
        throw "Tracking production readiness failed. Missing required file: $file"
    }
}

$trackingSource = Get-Content -LiteralPath "frontend/src/pages/tracking.rs" -Raw
$forbiddenSourceTerms = @(
    "demo tracking row",
    "fake map point",
    "placeholder eta",
    "fabricated tracking record"
)

foreach ($term in $forbiddenSourceTerms) {
    if ($trackingSource.ToLowerInvariant().Contains($term)) {
        throw "Tracking production readiness failed. Forbidden frontend tracking term found: $term"
    }
}

$routeDocs = Get-Content -LiteralPath "apiroutes.md" -Raw
$requiredRouteDocs = @(
    "GET /api/loadboard/loads/tracking",
    "GET /api/loadboard/loads/:id/tracking",
    "GET /api/loadboard/loads/:id/tracking/events",
    "POST /api/loadboard/loads/:id/tracking/check-calls",
    "POST /api/loadboard/loads/:id/tracking/eta",
    "POST /api/loadboard/loads/:id/tracking/gps/retry",
    "GET /api/loadboard/loads/tracking/export",
    "GET /api/loadboard/loads/tracking/dashboard",
    "Tracking production readiness review"
)

foreach ($required in $requiredRouteDocs) {
    if (-not $routeDocs.Contains($required)) {
        throw "Tracking production readiness failed. Missing route documentation: $required"
    }
}

$review = Get-Content -LiteralPath "docs/tracking-production-readiness-review.md" -Raw
$requiredReviewTerms = @(
    "no demo data",
    "tenant isolation",
    "permissions",
    "observability",
    "rollback",
    "engineering signoff",
    "operations signoff",
    "database signoff",
    "business signoff",
    "release blocked"
)

foreach ($term in $requiredReviewTerms) {
    if (-not $review.ToLowerInvariant().Contains($term)) {
        throw "Tracking production readiness failed. Missing readiness review term: $term"
    }
}

if (-not $SkipCargo) {
    cargo test -p broker-backend --bin broker-backend tracking_production_readiness_review_has_executable_release_gate
    if ($LASTEXITCODE -ne 0) {
        throw "Tracking production readiness backend verification failed."
    }
}

Write-Output "Tracking production readiness check passed."
