$ErrorActionPreference = "Stop"

$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$sourcePath = Join-Path $root "frontend/src/pages/shippers.rs"
$docPath = Join-Path $root "docs/shippers-risk-labels.md"
$routesPath = Join-Path $root "apiroutes.md"
$scriptPath = $PSCommandPath

foreach ($path in @($sourcePath, $docPath, $routesPath, $scriptPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw
$script = Get-Content -LiteralPath $scriptPath -Raw

$controls = @(
    "shipper_risk_label_supported_categories",
    "shipper_risk_label_task_classification",
    "shipper_risk_label_high_risk_verification",
    "shipper_risk_label_release_blockers",
    "shipper_risk_label_acceptance",
    "shipper_risk_label_route_impact"
)

$terms = @(
    "ShipperRiskLabelPolicy",
    "ShipperRiskLabel",
    "shipper_risk_label_policies",
    "shipper_risk_labels",
    "shipper_risk_label_rows",
    "shipper_risk_label_requires_extra_verification",
    "shipper_risk_labels_contract_maps_high_risk_release_blockers_and_acceptance",
    "risk_key",
    "risk_label",
    "risk_category",
    "severity",
    "task_scope",
    "route_scope",
    "extra_verification",
    "release_blocker_rule",
    "risk_acceptance",
    "route_impact",
    "Label tasks with security, migration, performance, external dependency, production deploy, compliance, pickup rules, EDI/API mapping, data quality, and restricted instruction risk",
    "Require extra verification for high-risk labels",
    "Use labels in release blockers",
    "Document risk acceptance",
    "risk: security",
    "risk: migration",
    "risk: performance",
    "risk: external dependency",
    "risk: production deploy",
    "risk: compliance",
    "risk: pickup rules",
    "risk: EDI/API mapping",
    "risk: data quality",
    "risk: restricted instruction",
    "shipper_risk_label_missing",
    "shipper_risk_label_high_risk_verification_missing",
    "shipper_risk_label_release_blocker_missing",
    "shipper_risk_label_acceptance_missing",
    "shipper_risk_label_route_impact_missing",
    "docs/shippers-risk-labels.md",
    "scripts/shippers-risk-labels-check.ps1",
    "Shippers risk labels contract passed."
) + $controls

foreach ($term in $terms) {
    foreach ($content in @($source, $doc, $routes, $script)) {
        if (-not $content.Contains($term)) {
            throw "Missing Shipper risk labels contract term: $term"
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

$sectionPattern = "Shipper risk labels are documented[\s\S]*?This risk labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\."
$routeSection = [regex]::Match($routes, $sectionPattern)
if (-not $routeSection.Success) {
    throw "Missing Shipper risk labels section in apiroutes.md"
}

foreach ($route in $shipperRoutes) {
    foreach ($content in @($routeSection.Value, $doc, $script)) {
        if (-not $content.Contains($route)) {
            throw "Missing Shipper risk labels route coverage: $route"
        }
    }
}

"Shippers risk labels contract passed."
"route_count=$($shipperRoutes.Count)"
