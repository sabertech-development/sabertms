$ErrorActionPreference = "Stop"

$doc = Get-Content "docs/rates-db-readiness-baseline.md" -Raw
$sql = Get-Content "scripts/rates-db-readiness-select-only.sql" -Raw
$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$required = @(
    'finance_rates',
    'finance_rate_versions',
    'finance_rate_formulas',
    'finance_rate_books',
    'finance_rate_saved_views',
    'finance_rate_import_batches',
    'finance_rate_exports',
    'finance_rate_approvals',
    'finance_rate_documents',
    'finance_rate_usage_snapshots',
    'finance_rate_conflicts',
    'finance_rate_notifications',
    'finance_rate_legal_holds',
    'finance_rate_events',
    'finance_rate_outbox',
    'finance_rate_audit',
    'finance_rate_idempotency_keys',
    'finance_rate_kill_switches',
    'finance_rate_consumer_registry',
    'finance_rate_visibility_policies',
    'finance_rate_diagnostics',
    'tenant index',
    'customer index',
    'carrier index',
    'lane index',
    'location hierarchy index',
    'effective dates index',
    'approval state index',
    'conflict state index',
    'import batch index',
    'usage index',
    'active lookup index',
    'rate book index',
    'legal hold index',
    'event state index',
    'formula version index',
    'finance_rates_read',
    'finance_rates_write',
    'finance_rates_event_replay'
)

foreach ($marker in $required) {
    if ($doc -notlike "*$marker*") {
        throw "Missing readiness doc marker: $marker"
    }
}

foreach ($marker in @('finance_rate_database_readiness_context', 'select_only_readiness_script', 'missing_tables_indexes_or_role_grants_fail_gate')) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend readiness marker: $marker"
    }
}

foreach ($forbidden in @('insert ', 'update ', 'delete ', 'drop ', 'alter ', 'create ', 'truncate ', 'grant ', 'revoke ')) {
    if ($sql.ToLowerInvariant() -like "*$forbidden*") {
        throw "Readiness SQL is not SELECT-only; found $forbidden"
    }
}

if ($sql.ToLowerInvariant() -notlike "*select *") {
    throw "Readiness SQL has no SELECT statements"
}

foreach ($marker in @('Rates Task 30 database readiness and migration baseline route impact', 'No new browser or API route is added', 'scripts/rates-db-readiness-select-only.sql', 'Missing tables, indexes, or role grants fail')) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 30 - Implement Database Readiness And Migration Baseline*") {
    throw "Task 30 still present in rates.md"
}

Write-Host "Rates Task 30 database readiness check passed."
