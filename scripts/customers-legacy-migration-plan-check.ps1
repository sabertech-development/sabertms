$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-legacy-migration-plan.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocTerms = @(
    'Customer Legacy Migration Plan',
    'Field Mapping',
    'Validation Gates',
    'Migration Exception Report',
    'Rollback Or Forward-Fix Path',
    'Production Signoff',
    'legacy_customer_id',
    'customer_external_identifiers',
    'customers',
    'contacts',
    'locations',
    'customer_billing_rules',
    'customer_service_rules',
    'customer_tender_rules',
    'customer_document_requirements',
    'duplicate_customer_name',
    'missing_customer_contact',
    'missing_customer_location',
    'invalid_customer_billing_rule',
    'invalid_customer_legacy_external_id',
    'migration_run_id',
    'exception report',
    'created_count=0',
    'rollback',
    'forward-fix'
)

$RequiredFrontendTerms = @(
    'CustomerLegacyMigrationFieldMapping',
    'CustomerLegacyMigrationValidationRule',
    'CustomerLegacyMigrationRollbackStep',
    'customer_legacy_migration_field_mappings',
    'customer_legacy_migration_validation_rules',
    'customer_legacy_migration_rollback_steps',
    'legacy_customer_id',
    'customer_external_identifiers',
    'duplicate_customers',
    'missing_contacts',
    'missing_locations',
    'invalid_billing_rules',
    'invalid_external_ids',
    'duplicate_customer_candidates',
    'missing_contact_rows',
    'missing_location_rows',
    'invalid_billing_rule_rows',
    'invalid_external_id_rows',
    'validation_only_first',
    'rollback',
    'forward_fix'
)

$RequiredRouteTerms = @(
    'Customer legacy migration planning',
    'docs/customers-legacy-migration-plan.md',
    'scripts/customers-legacy-migration-plan-check.ps1',
    'customer_legacy_migration_field_mappings',
    'duplicate customers',
    'missing contacts',
    'missing locations',
    'invalid billing rules',
    'invalid external ids',
    'migration exception report',
    'rollback or forward-fix decisions'
)

$RequiredScriptTerms = @(
    'docs/customers-legacy-migration-plan.md',
    'apiroutes.md',
    'frontend/src/pages/customers.rs',
    'Customers legacy migration plan contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredDocTerms) {
    if ($Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs missing: $Term"
    }
}
foreach ($Term in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend missing: $Term"
    }
}
foreach ($Term in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes missing: $Term"
    }
}
foreach ($Term in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "script source missing: $Term"
    }
}

if ($Docs.IndexOf('IBM deployment route', [StringComparison]::OrdinalIgnoreCase) -lt 0 -or
    $Docs.IndexOf('STLoads mutation path', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'docs missing no IBM/STLoads statement'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers legacy migration plan contract passed.'
