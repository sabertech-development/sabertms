$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-load-defaults.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$MigrationPath = Join-Path $Root 'backend/migrations/0168_customer_load_defaults.sql'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$CustomersFrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$LoadsFrontendPath = Join-Path $Root 'frontend/src/pages/loads.rs'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$CustomersFrontend = Get-Content -Raw -LiteralPath $CustomersFrontendPath
$LoadsFrontend = Get-Content -Raw -LiteralPath $LoadsFrontendPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'Customer Load Defaults',
    'customer_load_defaults',
    'Default mode',
    'Default equipment type',
    'Default commodity',
    'Temperature minimum and maximum',
    'Required reference types',
    'Insurance requirements',
    'Special instructions',
    'Override approval requirement',
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults',
    'New Load applies defaults only into empty operator fields',
    'customer_load_defaults_update',
    '0168_customer_load_defaults.sql',
    'no IBM deployment route',
    'no STLoads mutation path'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-load-defaults.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'create table if not exists customer_load_defaults',
    'default_mode',
    'default_equipment_type',
    'default_commodity',
    'temperature_min_f',
    'temperature_max_f',
    'reference_requirements',
    'insurance_requirements',
    'special_instructions',
    'override_permission_required',
    'customer_load_defaults_temperature_range_check',
    'unique (company_name, customer_id)'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults',
    'CustomerLoadDefaultsRecord',
    'CustomerLoadDefaultsRequest',
    'CustomerLoadDefaultsResponse',
    'validate_customer_load_defaults_request',
    'fetch_customer_load_defaults',
    'upsert_customer_load_defaults',
    'write_customer_load_defaults_audit',
    'customer_load_defaults_audit_event',
    'customer_load_defaults_update',
    'invalid_customer_temperature_range',
    'invalid_customer_default_mode',
    'invalid_customer_load_reference_requirement',
    'override_permission_required',
    'load_defaults',
    'customer_load_defaults_query_failed',
    'customer_load_defaults_update_failed',
    'customer_load_defaults_audit_failed'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend/src/api/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerLoadDefaultsRecord',
    'load_defaults: CustomerLoadDefaultsRecord',
    'Load Defaults',
    'temperature_range_value',
    'reference_requirements',
    'override_permission_required',
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults'
)) {
    if ($CustomersFrontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend/src/pages/customers.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'NewLoadCustomerDefaults',
    'load_defaults: Option<NewLoadCustomerDefaults>',
    'new_load_apply_customer_defaults',
    'new_load_customer_default_handling',
    'default_equipment_type',
    'default_commodity',
    'temperature_min_f',
    'temperature_max_f',
    'reference_requirements',
    'insurance_requirements',
    'special_instructions',
    'override_permission_required',
    'Operator override'
)) {
    if ($LoadsFrontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend/src/pages/loads.rs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults',
    'docs/customers-load-defaults.md',
    'scripts/customers-load-defaults-check.ps1',
    'customer_load_defaults_update'
)) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults',
    'customer_load_defaults_update'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-documentation.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0168_customer_load_defaults.sql',
    'compensating',
    'customer load defaults'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/migration-rollback-classification.md: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-load-defaults.md',
    'backend/migrations/0168_customer_load_defaults.sql',
    'frontend/src/pages/loads.rs',
    'Customers load defaults contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "scripts/customers-load-defaults-check.ps1: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Host "Missing: $_" }
    throw "Customers load defaults contract failed with $($Missing.Count) missing item(s)."
}

Write-Host 'Customers load defaults contract passed.'
