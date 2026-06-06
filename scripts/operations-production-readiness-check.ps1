param(
    [switch]$SkipCargo
)

$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "docs/operations-production-readiness-review.md",
    "docs/operations-production-evidence-index.md",
    "apiroutes.md",
    "scripts/operations-production-evidence-check.ps1",
    "docs/operations-code-engine-log-review.md",
    "scripts/operations-code-engine-log-review-check.ps1",
    "docs/operations-live-browser-console-check.md",
    "scripts/operations-live-browser-console-check.ps1",
    "docs/operations-migration-dry-run-evidence.md",
    "scripts/operations-migration-dry-run-check.ps1",
    "scripts/operations-route-documentation-drift-check.ps1",
    "scripts/operations-error-copy-check.ps1",
    "scripts/check-migration-manifest.ps1",
    "scripts/check-migration-rollback-classification.ps1",
    "docs/migration-rollback-classification.md",
    "frontend/src/pages/search.rs",
    "frontend/src/pages/dashboard.rs",
    "frontend/src/pages/loads.rs",
    "frontend/src/pages/tasks.rs",
    "frontend/src/pages/load_boards.rs",
    "frontend/src/pages/tracking.rs",
    "frontend/src/pages/ltl_orders.rs",
    "frontend/src/pages/edi.rs",
    "frontend/src/pages/documents.rs",
    "frontend/src/pages/document_templates.rs"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path -LiteralPath $file)) {
        throw "Operations production readiness failed. Missing required file: $file"
    }
}

$sourceFiles = @(
    "frontend/src/pages/search.rs",
    "frontend/src/pages/dashboard.rs",
    "frontend/src/pages/loads.rs",
    "frontend/src/pages/tasks.rs",
    "frontend/src/pages/load_boards.rs",
    "frontend/src/pages/tracking.rs",
    "frontend/src/pages/ltl_orders.rs",
    "frontend/src/pages/edi.rs",
    "frontend/src/pages/documents.rs",
    "frontend/src/pages/document_templates.rs"
)

$forbiddenSourceTerms = @(
    "demo operations row",
    "placeholder operations row",
    "fake operations record",
    "unreachable operations button"
)

foreach ($file in $sourceFiles) {
    $source = (Get-Content -LiteralPath $file -Raw).ToLowerInvariant()
    foreach ($term in $forbiddenSourceTerms) {
        if ($source.Contains($term)) {
            throw "Operations production readiness failed. Forbidden source term '$term' found in $file"
        }
    }
}

$routeDocs = Get-Content -LiteralPath "apiroutes.md" -Raw
$requiredRouteDocs = @(
    "GET /api/operations/command-center",
    "GET /api/operations/exceptions",
    "POST /api/operations/exceptions",
    "PATCH /api/operations/exceptions/:exception_id",
    "POST /api/operations/exceptions/:exception_id/assign",
    "POST /api/operations/exceptions/:exception_id/escalate",
    "POST /api/operations/exceptions/:exception_id/resolve",
    "POST /api/operations/exceptions/:exception_id/reopen",
    "GET /api/operations/preferences",
    "PUT /api/operations/preferences",
    "GET /api/operations/saved-views",
    "PUT /api/operations/saved-views",
    "DELETE /api/operations/saved-views/:view_id",
    "GET /api/operations/sla-rules",
    "POST /api/operations/sla-rules",
    "GET /api/operations/reason-codes",
    "POST /api/operations/reason-codes",
    "GET /api/operations/handoffs",
    "POST /api/operations/handoffs",
    "GET /api/operations/supervisor-reviews",
    "POST /api/operations/supervisor-reviews",
    "POST /api/operations/supervisor-reviews/:review_id/decision",
    "GET /api/operations/data-quality",
    "POST /api/operations/data-quality/:issue_id/correction",
    "POST /api/operations/exports",
    "GET /api/operations/exports/:export_id/download",
    "GET /api/operations/retention-policy",
    "POST /api/operations/legal-holds",
    "GET /api/operations/activity",
    "GET /api/operations/visibility-contract",
    "GET /api/operations/observability",
    "POST /api/operations/bulk-review",
    "GET /api/operations/audit",
    "Operations production readiness review"
)

foreach ($required in $requiredRouteDocs) {
    if (-not $routeDocs.Contains($required)) {
        throw "Operations production readiness failed. Missing route documentation: $required"
    }
}

$review = Get-Content -LiteralPath "docs/operations-production-readiness-review.md" -Raw
$reviewLower = $review.ToLowerInvariant()
$requiredReviewTerms = @(
    "smoke tests per operations tab",
    "migration validation",
    "route documentation",
    "production evidence index",
    "no placeholder data",
    "no unreachable buttons",
    "broken auth",
    "cross-company leaks",
    "engineering signoff",
    "operations signoff",
    "database signoff",
    "security signoff",
    "business signoff",
    "accepted operations release gaps",
    "owner, reason, user impact, risk level, mitigation, follow-up target, and approval",
    "release is blocked when an accepted gap lacks owner, mitigation, or approval",
    "release blocked",
    "cargo test --workspace",
    "powershell -executionpolicy bypass -file scripts/check-migration-manifest.ps1",
    "powershell -executionpolicy bypass -file scripts/check-migration-rollback-classification.ps1",
    "powershell -executionpolicy bypass -file scripts/operations-production-evidence-check.ps1",
    "powershell -executionpolicy bypass -file scripts/operations-error-copy-check.ps1",
    "stloads remains the loadboard of record"
)

foreach ($term in $requiredReviewTerms) {
    if (-not $reviewLower.Contains($term)) {
        throw "Operations production readiness failed. Missing readiness review term: $term"
    }
}

$index = Get-Content -LiteralPath "docs/operations-production-evidence-index.md" -Raw
$requiredAcceptedGapTerms = @(
    "Accepted Operations Release Gaps",
    "owner, reason, user impact, risk level, mitigation, follow-up target, and approval",
    "release is blocked when any accepted gap lacks owner, mitigation, or approval",
    "none accepted for current evidence package"
)

foreach ($term in $requiredAcceptedGapTerms) {
    if (-not $index.Contains($term)) {
        throw "Operations production readiness failed. Missing accepted gap evidence term: $term"
    }
}

powershell -ExecutionPolicy Bypass -File scripts/operations-production-evidence-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness evidence index check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/operations-code-engine-log-review-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness Code Engine log review check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/operations-live-browser-console-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness live browser console check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/operations-migration-dry-run-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness migration dry-run evidence check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/operations-route-documentation-drift-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness route documentation drift check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/operations-error-copy-check.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness error-copy check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness migration manifest check failed."
}

powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
if ($LASTEXITCODE -ne 0) {
    throw "Operations production readiness migration rollback classification check failed."
}

if (-not $SkipCargo) {
    cargo test -p broker-backend --bin broker-backend operations_release_readiness_review_has_executable_release_gate
    if ($LASTEXITCODE -ne 0) {
        throw "Operations production readiness backend verification failed."
    }

    cargo test --workspace
    if ($LASTEXITCODE -ne 0) {
        throw "Operations production readiness workspace tests failed."
    }
}

Write-Output "Operations production readiness check passed."
