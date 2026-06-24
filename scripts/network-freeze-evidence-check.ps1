$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$FrontendPath = Join-Path $Root 'frontend/src/app.rs'
$ApiModPath = Join-Path $Root 'backend/src/api/mod.rs'

$ApiFiles = @(
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/assets.rs',
    'backend/src/api/locations.rs'
) | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in @($EvidencePath, $RoutesPath, $NetworkPlanPath, $FrontendPath, $ApiModPath) + $ApiFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Network freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ApiMod = Get-Content -Raw -LiteralPath $ApiModPath
$ApiSource = ($ApiFiles | ForEach-Object { Get-Content -Raw -LiteralPath $_ }) -join "`n"

$BrowserRoutes = @(
    '/customers',
    '/customers/:customer_id',
    '/shippers',
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    '/assets',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/assignments',
    '/locations',
    '/locations/:location_id',
    '/network',
    '/network/search',
    '/network/contacts',
    '/network/approvals',
    '/network/risk',
    '/network/data-quality'
)

$RegisteredBrowserRoutes = @(
    '/customers',
    '/customers/:customer_id',
    '/shippers',
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    '/assets',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/assignments',
    '/locations',
    '/locations/:location_id'
)

$ApiRoutes = @(
    'GET /api/customers',
    'POST /api/customers',
    'GET /api/customers/:id',
    'PATCH /api/customers/:id',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'POST /api/shippers/import/validate',
    'POST /api/shippers/import',
    'GET /api/shippers/export',
    'GET /api/carriers',
    'POST /api/carriers',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'POST /api/carriers/import/validate',
    'POST /api/carriers/import',
    'GET /api/carriers/export',
    'GET /api/assets',
    'POST /api/assets',
    'GET /api/assets/:id',
    'PATCH /api/assets/:id',
    'POST /api/assets/import/validate',
    'POST /api/assets/import',
    'GET /api/assets/export',
    'GET /api/locations',
    'POST /api/locations',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'POST /api/locations/import/validate',
    'POST /api/locations/import',
    'GET /api/locations/export'
)

$EvidenceTerms = @(
    'final_freeze_status',
    'owner_signoff_status',
    'database_readiness_status',
    'compile_runtime_status',
    'route_inventory_status',
    'write_surface_decision_status',
    'cross_module_relationship_status',
    'permission_redaction_status',
    'audit_evidence_status',
    'import_export_status',
    'observability_status',
    'accessibility_browser_status',
    'disaster_recovery_status',
    'Permission Matrix',
    'Redaction Matrix',
    'Audit Matrix',
    'Negative-Path Matrix',
    'Import And Export Matrix',
    'Database Readiness',
    'Observability',
    'Owner Signoff',
    'Network command-center browser routes',
    'not_run_by_instruction',
    'batch_1_status: evidence_complete'
)

$SourceTerms = @(
    '.nest("/customers", customer_routes())',
    '.nest("/assets", asset_routes(state.clone()))',
    '.nest("/carriers", carrier_routes())',
    '.nest("/shippers", shipper_routes(state.clone()))',
    '.nest("/locations", location_routes(state))',
    'pub fn customer_routes',
    'pub fn shipper_routes',
    'pub fn carrier_routes',
    'pub fn asset_routes',
    'pub fn location_routes',
    '.route("/", get(list_customers).post(create_customer))',
    '.route("/", get(list_shippers).post(create_shipper))',
    '.route("/", get(list_carriers).post(create_carrier))',
    '.route("/", get(list_assets).post(create_asset))',
    '.route("/", get(list_locations).post(create_location))',
    '.route("/import/validate"',
    '.route("/import"',
    '.route("/export"',
    '.route("/:id",'
)

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($BrowserRoutes + $ApiRoutes + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($BrowserRoutes + $ApiRoutes + $EvidenceTerms)
Require-Terms -Name 'frontend' -Content $Frontend -Terms $RegisteredBrowserRoutes
Require-Terms -Name 'api mod' -Content $ApiMod -Terms @('/customers', '/assets', '/carriers', '/shippers', '/locations')
Require-Terms -Name 'api source' -Content ($ApiMod + "`n" + $ApiSource) -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell')) {
    $Missing += 'network.md: Batch 1 was not removed after completion'
}

$ForbiddenEvidenceTerms = @(
    'password=',
    'secret=',
    'token=',
    'postgres://actual',
    'raw provider payload sample'
)

foreach ($Term in $ForbiddenEvidenceTerms) {
    if ($Evidence.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "evidence forbidden term: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network freeze evidence contract passed; batch=1; route_families=5; browser_routes=18'
