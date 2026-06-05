$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param(
        [string]$Path,
        [string]$Needle,
        [string]$Label
    )

    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$loadboard = 'backend/src/api/loadboard.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0205_customer_carrier_insurance_requirements.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-carrier-insurance-requirements.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $loadboard, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    'GET /api/customers/:id/carrier-insurance-requirements',
    'PUT /api/customers/:id/carrier-insurance-requirements',
    'carrier_insurance_requirements',
    'CustomerCarrierInsuranceRequirementRecord',
    'CustomerCarrierInsuranceRequirementRequest',
    'CustomerCarrierInsuranceRequirementsResponse',
    'validate_customer_carrier_insurance_requirements_request',
    'customer_carrier_insurance_assignment_blockers',
    'fetch_customer_carrier_insurance_requirements',
    'replace_customer_carrier_insurance_requirements',
    'write_customer_carrier_insurance_requirements_audit',
    'customer_carrier_insurance_requirements_audit_event',
    'customer_carrier_insurance_requirements_update',
    'missing_customer_carrier_insurance_coverage_type',
    'invalid_customer_carrier_insurance_coverage_type',
    'invalid_customer_carrier_insurance_amount',
    'invalid_customer_carrier_insurance_date_range',
    'duplicate_customer_carrier_insurance_requirement',
    'too_many_customer_carrier_insurance_requirements',
    'customer_carrier_insurance_requirements_query_failed',
    'customer_carrier_insurance_requirements_update_failed',
    'customer_carrier_insurance_requirements_audit_failed'
)) {
    Assert-Contains $backend $needle 'backend customer carrier insurance contract'
}

foreach ($needle in @(
    'create table if not exists customer_carrier_insurance_requirements',
    'customer_id uuid not null references customers(id) on delete cascade',
    'minimum_coverage_amount numeric',
    'validate_before_assignment boolean not null default true',
    'blocker_message text',
    'customer_carrier_insurance_requirements_company_customer_coverage_unique',
    'customer_carrier_insurance_requirements_coverage_type_check',
    'customer_carrier_insurance_requirements_amount_check',
    'customer_carrier_insurance_requirements_date_range_check',
    'idx_customer_carrier_insurance_requirements_assignment'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'carrier_insurance_blocker_source',
    'customer_carrier_insurance_requirements',
    'Customer carrier insurance requirement failed'
)) {
    Assert-Contains $loadboard $needle 'Loads carrier assignment blocker surface'
}

foreach ($needle in @(
    'carrier_insurance_requirements',
    'CustomerCarrierInsuranceRequirementRecord',
    'customer_carrier_insurance_requirement_table_rows',
    'Carrier Insurance',
    'customer_carrier_insurance_assignment',
    'missing_customer_carrier_insurance_coverage_type',
    'customer_carrier_insurance_requirements_audit_failed'
)) {
    Assert-Contains $frontend $needle 'frontend customer carrier insurance contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'carrier-insurance-requirements',
        'customer_carrier_insurance_requirements',
        'carrier_insurance_requirements',
        'Loads'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0205_customer_carrier_insurance_requirements.sql' 'rollback classification'
Assert-Contains $manifest '0205_customer_carrier_insurance_requirements.sql' 'migration manifest'

Write-Output 'Customers carrier insurance requirements contract passed.'
