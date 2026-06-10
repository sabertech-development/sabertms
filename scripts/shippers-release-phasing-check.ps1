$ErrorActionPreference = "Stop"

$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$sourcePath = Join-Path $root "frontend/src/pages/shippers.rs"
$docPath = Join-Path $root "docs/shippers-release-phasing.md"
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
    "shipper_release_phase_v1_required_scope",
    "shipper_release_phase_v1_blockers",
    "shipper_release_phase_later_hardening",
    "shipper_release_phase_deferred_scope",
    "shipper_release_phase_task_links",
    "shipper_release_phase_batch_review",
    "shipper_release_phase_route_impact"
)

$terms = @(
    "ShipperReleasePhasePolicy",
    "ShipperReleasePhase",
    "shipper_release_phase_policies",
    "shipper_release_phases",
    "shipper_release_phase_rows",
    "shipper_release_phase_blocks_production",
    "shipper_release_phasing_contract_defines_v1_blockers_hardening_deferred_and_task_links",
    "phase_key",
    "phase_label",
    "scope_type",
    "required_features",
    "blocker_criteria",
    "task_numbers",
    "review_gate",
    "route_impact",
    "Define v1 required scope, v1 blockers, later hardening, and deferred scope",
    "Identify which shipper features must ship before production",
    "Link release phases to task numbers",
    "Review release phase before implementation batches",
    "shipper_release_phase_missing",
    "shipper_release_phase_blocker_unresolved",
    "shipper_release_phase_hardening_misclassified",
    "shipper_release_phase_deferred_scope_unapproved",
    "shipper_release_phase_task_link_missing",
    "shipper_release_phase_batch_review_missing",
    "shipper_release_phase_route_impact_missing",
    "docs/shippers-release-phasing.md",
    "scripts/shippers-release-phasing-check.ps1",
    "Shippers release phasing contract passed."
) + $controls

foreach ($term in $terms) {
    foreach ($content in @($source, $doc, $routes, $script)) {
        if (-not $content.Contains($term)) {
            throw "Missing Shipper release phasing contract term: $term"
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

$sectionPattern = "Shipper release phasing is documented[\s\S]*?This release phasing pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\."
$routeSection = [regex]::Match($routes, $sectionPattern)
if (-not $routeSection.Success) {
    throw "Missing Shipper release phasing section in apiroutes.md"
}

foreach ($route in $shipperRoutes) {
    foreach ($content in @($routeSection.Value, $doc, $script)) {
        if (-not $content.Contains($route)) {
            throw "Missing Shipper release phasing route coverage: $route"
        }
    }
}

"Shippers release phasing contract passed."
"route_count=$($shipperRoutes.Count)"
