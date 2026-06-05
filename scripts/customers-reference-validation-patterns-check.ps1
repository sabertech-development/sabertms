Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param([string]$Path, [string]$Needle, [string]$Label)
    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0219_customer_reference_validation_patterns.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$apiRoutes = 'apiroutes.md'
$featureDoc = 'docs/customers-reference-validation-patterns.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $apiRoutes, $featureDoc, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required artifact: $path" }
}

foreach ($needle in @(
    '/:id/reference-validation-patterns',
    'get_customer_reference_validation_patterns',
    'put_customer_reference_validation_patterns',
    'CustomerReferenceValidationPatternRecord',
    'CustomerReferenceValidationPatternRequest',
    'CustomerReferenceValidationPatternsResponse',
    'validate_customer_reference_validation_patterns_request',
    'fetch_customer_reference_validation_patterns',
    'replace_customer_reference_validation_patterns',
    'write_customer_reference_validation_patterns_audit',
    'customer_reference_validation_patterns_audit_event',
    'customer_reference_validation_patterns_update',
    'customer_reference_validation_patterns_query_failed',
    'customer_reference_validation_patterns_update_failed',
    'customer_reference_validation_patterns_audit_failed',
    'missing_customer_reference_name',
    'invalid_customer_reference_regex_pattern',
    'invalid_customer_reference_length_rule',
    'duplicate_customer_reference_name',
    'invalid_customer_reference_effective_date_range',
    'customer_reference_validation_failed',
    'validate_customer_references_for_new_load',
    'validate_customer_references_for_tender_intake',
    'customer_reference_validation_errors',
    'regex_pattern',
    'min_length',
    'max_length',
    'unique_per_load',
    'effective_start_date',
    'effective_end_date'
)) { Assert-Contains $backend $needle 'backend reference validation pattern contract' }

foreach ($needle in @(
    'create table if not exists customer_reference_validation_patterns',
    'reference_name text not null',
    'regex_pattern text',
    'min_length integer',
    'max_length integer',
    'unique_per_load boolean not null default false',
    'effective_start_date date',
    'effective_end_date date',
    'customer_reference_validation_patterns_name_unique',
    'customer_reference_validation_patterns_length_check',
    'idx_customer_reference_validation_patterns_customer',
    'idx_customer_reference_validation_patterns_effective'
)) { Assert-Contains $migration $needle 'migration reference validation pattern contract' }

foreach ($needle in @(
    'reference_validation_patterns',
    'CustomerReferenceValidationPatternRecord',
    'customer_reference_validation_patterns_table_rows',
    'Reference Validation',
    'customer_reference_validation_pattern_rule_label',
    'customer_reference_validation_patterns_update_failed'
)) { Assert-Contains $frontend $needle 'frontend reference validation pattern contract' }

foreach ($path in @($routeDocs, $apiRoutes, $featureDoc)) {
    foreach ($needle in @(
        'reference-validation-patterns',
        'customer_reference_validation_patterns',
        'required reference names',
        'regex patterns',
        'length rules',
        'uniqueness rules',
        'effective dates',
        'New Load',
        'tender intake',
        'operator-facing validation errors',
        'customer_reference_validation_patterns_update'
    )) { Assert-Contains $path $needle 'documentation reference validation pattern contract' }
}

Assert-Contains $rollback '0219_customer_reference_validation_patterns.sql' 'rollback classification'
Assert-Contains $manifest '0219_customer_reference_validation_patterns.sql' 'migration manifest'

Write-Output 'Customers reference validation patterns contract passed.'
