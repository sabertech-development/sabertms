$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$backend = Get-Content -LiteralPath (Join-Path $root 'backend/src/api/assets.rs') -Raw
$frontend = Get-Content -LiteralPath (Join-Path $root 'frontend/src/pages/assets.rs') -Raw
$routes = Get-Content -LiteralPath (Join-Path $root 'apiroutes.md') -Raw
$docs = Get-Content -LiteralPath (Join-Path $root 'docs/assets-fuel-energy-tracking.md') -Raw
$migration = Get-Content -LiteralPath (Join-Path $root 'backend/migrations/0309_asset_fuel_energy_events.sql') -Raw

$requiredDocs = @(
    'Assets Fuel And Energy Tracking',
    'fuel level',
    'fuel purchases',
    'fuel card reference',
    'energy charge events',
    'cost when permissioned',
    'fuel efficiency',
    'assets, drivers, loads, and invoices',
    'Permission-gate cost fields'
)

$requiredImplementation = @(
    'AssetFuelEnergyEventRecord',
    'AssetFuelEnergySummary',
    'AssetFuelEnergyResponse',
    'AssetFuelEnergyMutationResponse',
    'AssetFuelEnergyEventCreateRequest',
    'asset_fuel_energy_events',
    'validate_asset_fuel_energy_event_create_request',
    'asset_can_view_fuel_energy_costs',
    'asset_fuel_efficiency_mpg',
    'asset_energy_efficiency_miles_per_kwh',
    'asset_fuel_energy_audit_event',
    'asset_fuel_energy_event_created',
    'asset_fuel_energy_audit_failed',
    'GET /api/assets/:id/fuel-energy',
    'POST /api/assets/:id/fuel-energy',
    'Fuel/Energy'
)

$requiredRoutes = @(
    'Asset fuel and energy tracking is documented in `docs/assets-fuel-energy-tracking.md`',
    'scripts/assets-fuel-energy-tracking-check.ps1',
    'fuel level, fuel purchases, fuel card reference, energy charge events, cost when permissioned, and fuel efficiency',
    'assets, drivers, loads, and invoices',
    'permission-gate cost fields',
    'asset_fuel_energy_events',
    'asset_fuel_energy_audit_event',
    'GET /api/assets/:id/fuel-energy',
    'POST /api/assets/:id/fuel-energy',
    '/assets?selected_id={asset_id}'
)

foreach ($term in $requiredDocs) {
    if ($docs.IndexOf($term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing fuel and energy documentation term: $term"
    }
}

$implementationCorpus = "$backend`n$frontend`n$migration"
foreach ($term in $requiredImplementation) {
    if ($implementationCorpus.IndexOf($term, [StringComparison]::Ordinal) -lt 0) {
        throw "Missing fuel and energy implementation term: $term"
    }
}

foreach ($term in $requiredRoutes) {
    if ($routes.IndexOf($term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing fuel and energy route inventory term: $term"
    }
}

Write-Host 'Assets fuel and energy tracking contract passed.'
