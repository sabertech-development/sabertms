$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$sourcePath = Join-Path $repoRoot "frontend/src/pages/shippers.rs"
$routesPath = Join-Path $repoRoot "apiroutes.md"
$docsPath = Join-Path $repoRoot "docs/shippers-migration-risk-classification.md"
$scriptPath = $PSCommandPath

$source = Get-Content -Raw -Path $sourcePath
$routes = Get-Content -Raw -Path $routesPath
$docs = Get-Content -Raw -Path $docsPath
$script = Get-Content -Raw -Path $scriptPath

$requiredTerms = @(
    "ShipperMigrationRiskClassificationPolicy",
    "ShipperMigrationRiskClassification",
    "shipper_migration_risk_classification_policies",
    "shipper_migration_risk_classification_rows",
    "shipper_migration_high_risk_requires_extra_verification",
    "shipper_migration_risk_low_medium_high_classification",
    "shipper_migration_risk_destructive_change_detection",
    "shipper_migration_risk_backfill_tenant_data_loss_detection",
    "shipper_migration_risk_high_risk_verification",
    "shipper_migration_risk_route_impact",
    "migration_key",
    "risk_level",
    "destructive_changes",
    "backfill_required",
    "tenant_isolation_risk",
    "data_loss_risk",
    "rollback_or_forward_fix_path",
    "extra_verification_required",
    "route_impact",
    "audit_state",
    "Classify shipper migrations as low, medium, or high risk",
    "Identify destructive changes, backfills, tenant isolation risk, data-loss risk, and rollback or forward-fix path",
    "Require extra verification for high-risk migrations",
    "Document route impact",
    "shipper_migration_risk_level_invalid",
    "shipper_migration_destructive_change_review_required",
    "shipper_migration_backfill_tenant_data_loss_review_required",
    "shipper_migration_high_risk_verification_required",
    "shipper_migration_route_impact_missing",
    "docs/shippers-migration-risk-classification.md",
    "scripts/shippers-migration-risk-classification-check.ps1",
    "Shippers migration risk classification contract passed."
)

foreach ($term in $requiredTerms) {
    foreach ($content in @($source, $routes, $docs, $script)) {
        if (-not $content.Contains($term)) {
            throw "Missing Shipper migration risk classification contract term: $term"
        }
    }
}

$shipperRoutes = @(
    "GET /api/shippers",
    "POST /api/shippers",
    "GET /api/shippers/export",
    "POST /api/shippers/import",
    "POST /api/shippers/import/validate",
    "GET /api/shippers/:id",
    "PATCH /api/shippers/:id",
    "GET /api/shippers/:id/locations",
    "POST /api/shippers/:id/locations",
    "PATCH /api/shippers/:id/locations/:location_id",
    "GET /api/shippers/:id/geofences",
    "PUT /api/shippers/:id/geofences",
    "GET /api/shippers/:id/check-ins",
    "POST /api/shippers/:id/check-ins",
    "PATCH /api/shippers/:id/check-ins/:check_in_id",
    "GET /api/shippers/:id/load-history",
    "GET /api/shippers/:id/open-loads",
    "GET /api/shippers/:id/performance",
    "GET /api/shippers/:id/detention-analytics",
    "GET /api/shippers/:id/missed-pickups",
    "GET /api/shippers/:id/risk-flags",
    "GET /api/shippers/:id/data-quality",
    "GET /api/shippers/:id/block",
    "POST /api/shippers/:id/block",
    "POST /api/shippers/:id/block/restore",
    "GET /api/shippers/:id/needs-review",
    "POST /api/shippers/:id/needs-review",
    "POST /api/shippers/:id/needs-review/complete",
    "GET /api/shippers/:id/archive",
    "POST /api/shippers/:id/archive",
    "POST /api/shippers/:id/archive/restore",
    "GET /api/shippers/:id/duplicate-candidates",
    "POST /api/shippers/:id/duplicate-review",
    "POST /api/shippers/:id/merge",
    "GET /api/shippers/:id/tasks",
    "POST /api/shippers/:id/tasks",
    "GET /api/shippers/:id/pickup-rules",
    "PUT /api/shippers/:id/pickup-rules",
    "GET /api/shippers/:id/appointment-rules",
    "PUT /api/shippers/:id/appointment-rules",
    "GET /api/shippers/:id/access-rules",
    "PUT /api/shippers/:id/access-rules",
    "GET /api/shippers/:id/restricted-instructions",
    "PUT /api/shippers/:id/restricted-instructions",
    "GET /api/shippers/:id/commodity-rules",
    "PUT /api/shippers/:id/commodity-rules",
    "GET /api/shippers/:id/packaging-rules",
    "PUT /api/shippers/:id/packaging-rules",
    "GET /api/shippers/:id/document-requirements",
    "PUT /api/shippers/:id/document-requirements",
    "GET /api/shippers/:id/documents",
    "PUT /api/shippers/:id/documents",
    "GET /api/shippers/:id/load-defaults",
    "PUT /api/shippers/:id/load-defaults",
    "GET /api/shippers/:id/required-reference-rules",
    "PUT /api/shippers/:id/required-reference-rules",
    "GET /api/shippers/:id/contacts",
    "POST /api/shippers/:id/contacts",
    "PATCH /api/shippers/:id/contacts/:contact_id"
)

$sectionPattern = "Shipper migration risk classification is documented[\s\S]*?This migration risk classification pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\."
$routeSection = [regex]::Match($routes, $sectionPattern)
if (-not $routeSection.Success) {
    throw "Missing Shipper migration risk classification section in apiroutes.md"
}

foreach ($route in $shipperRoutes) {
    foreach ($content in @($routeSection.Value, $docs, $script)) {
        if (-not $content.Contains($route)) {
            throw "Missing Shipper migration risk route coverage: $route"
        }
    }
}

"Shippers migration risk classification contract passed."
"route_count=$($shipperRoutes.Count)"
