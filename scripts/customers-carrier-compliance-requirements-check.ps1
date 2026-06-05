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
$migration = 'backend/migrations/0206_customer_carrier_compliance_requirements.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$featureDoc = 'docs/customers-carrier-compliance-requirements.md'
$apiRoutes = 'apiroutes.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $loadboard, $frontend, $migration, $routeDocs, $featureDoc, $apiRoutes, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required artifact: $path"
    }
}

foreach ($needle in @(
    'GET /api/customers/:id/carrier-compliance-requirements',
    'PUT /api/customers/:id/carrier-compliance-requirements',
    'carrier_compliance_requirements',
    'CustomerCarrierComplianceRequirementRecord',
    'CustomerCarrierComplianceRequirementRequest',
    'CustomerCarrierComplianceRequirementsResponse',
    'validate_customer_carrier_compliance_requirements_request',
    'customer_carrier_compliance_assignment_blockers',
    'fetch_customer_carrier_compliance_requirements',
    'replace_customer_carrier_compliance_requirements',
    'write_customer_carrier_compliance_requirements_audit',
    'customer_carrier_compliance_requirements_audit_event',
    'customer_carrier_compliance_requirements_update',
    'missing_customer_carrier_compliance_requirement_type',
    'invalid_customer_carrier_compliance_requirement_type',
    'missing_customer_carrier_compliance_requirement_key',
    'missing_customer_carrier_compliance_requirement_label',
    'duplicate_customer_carrier_compliance_requirement',
    'too_many_customer_carrier_compliance_requirements',
    'invalid_customer_carrier_compliance_date_range',
    'missing_customer_carrier_compliance_override_reason',
    'customer_carrier_compliance_requirements_query_failed',
    'customer_carrier_compliance_requirements_update_failed',
    'customer_carrier_compliance_requirements_audit_failed'
)) {
    Assert-Contains $backend $needle 'backend customer carrier compliance contract'
}

foreach ($needle in @(
    'create table if not exists customer_carrier_compliance_requirements',
    'customer_id uuid not null references customers(id) on delete cascade',
    'carrier_id uuid references carriers(id) on delete set null',
    'document_id uuid references documents(id) on delete set null',
    'requirement_type text not null',
    'requirement_key text not null',
    'block_assignment boolean not null default true',
    'override_allowed boolean not null default false',
    'customer_carrier_compliance_requirements_company_customer_key_unique',
    'customer_carrier_compliance_requirements_type_check',
    'customer_carrier_compliance_requirements_override_reason_check',
    'idx_customer_carrier_compliance_requirements_assignment',
    'idx_customer_carrier_compliance_requirements_carrier',
    'idx_customer_carrier_compliance_requirements_document'
)) {
    Assert-Contains $migration $needle 'migration contract'
}

foreach ($needle in @(
    'carrier_compliance_blocker_source',
    'customer_carrier_compliance_requirements',
    'create_load_customer_carrier_compliance_blocker_source'
)) {
    Assert-Contains $loadboard $needle 'Loads carrier compliance blocker surface'
}

foreach ($needle in @(
    'carrier_compliance_requirements',
    'CustomerCarrierComplianceRequirementRecord',
    'customer_carrier_compliance_requirement_table_rows',
    'Carrier Compliance',
    'customer_carrier_compliance_links',
    'missing_customer_carrier_compliance_requirement_type',
    'customer_carrier_compliance_requirements_audit_failed'
)) {
    Assert-Contains $frontend $needle 'frontend customer carrier compliance contract'
}

foreach ($path in @($routeDocs, $featureDoc, $apiRoutes)) {
    foreach ($needle in @(
        'carrier-compliance-requirements',
        'customer_carrier_compliance_requirements',
        'carrier_compliance_requirements',
        'carrier',
        'document',
        'Loads'
    )) {
        Assert-Contains $path $needle 'documentation contract'
    }
}

Assert-Contains $rollback '0206_customer_carrier_compliance_requirements.sql' 'rollback classification'
Assert-Contains $manifest '0206_customer_carrier_compliance_requirements.sql' 'migration manifest'

Write-Output 'Customers carrier compliance requirements contract passed.'
