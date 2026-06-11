$ErrorActionPreference = "Stop"

$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$sourcePath = Join-Path $root "frontend/src/pages/shippers.rs"
$docPath = Join-Path $root "docs/shippers-owner-labels.md"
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
    "shipper_owner_label_supported_groups",
    "shipper_owner_label_task_accountability",
    "shipper_owner_label_route_accountability",
    "shipper_owner_label_signoff",
    "shipper_owner_label_change_history",
    "shipper_owner_label_route_impact"
)

$terms = @(
    "ShipperOwnerLabelPolicy",
    "ShipperOwnerLabel",
    "shipper_owner_label_policies",
    "shipper_owner_labels",
    "shipper_owner_label_rows",
    "shipper_owner_label_has_single_accountable_owner",
    "shipper_owner_labels_contract_maps_tasks_routes_signoff_and_changes",
    "owner_key",
    "accountable_owner",
    "supporting_owners",
    "task_scope",
    "route_scope",
    "signoff_required",
    "change_history",
    "route_impact",
    "Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner",
    "Use owner labels for signoff",
    "Keep one accountable owner per production route",
    "Document owner changes",
    "shipper_owner_label_missing",
    "shipper_owner_label_multiple_accountable_owners",
    "shipper_owner_label_signoff_missing",
    "shipper_owner_label_change_history_missing",
    "shipper_owner_label_route_impact_missing",
    "docs/shippers-owner-labels.md",
    "scripts/shippers-owner-labels-check.ps1",
    "Shippers owner labels contract passed.",
    "frontend owner",
    "backend owner",
    "middleware owner",
    "database owner",
    "docs owner",
    "QA owner",
    "DevOps owner",
    "dispatch owner",
    "customer operations owner",
    "carrier operations owner",
    "compliance owner",
    "warehouse operations owner"
) + $controls

foreach ($term in $terms) {
    foreach ($content in @($source, $doc, $routes, $script)) {
        if (-not $content.Contains($term)) {
            throw "Missing Shipper owner labels contract term: $term"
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

$sectionPattern = "Shipper owner labels are documented[\s\S]*?This owner labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\."
$routeSection = [regex]::Match($routes, $sectionPattern)
if (-not $routeSection.Success) {
    throw "Missing Shipper owner labels section in apiroutes.md"
}

foreach ($route in $shipperRoutes) {
    foreach ($content in @($routeSection.Value, $doc, $script)) {
        if (-not $content.Contains($route)) {
            throw "Missing Shipper owner labels route coverage: $route"
        }
    }
}

"Shippers owner labels contract passed."
"route_count=$($shipperRoutes.Count)"
