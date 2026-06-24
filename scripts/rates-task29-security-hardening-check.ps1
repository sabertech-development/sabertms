$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$markers = @(
    'finance_rate_security_hardening_context',
    '/api/finance/rates*',
    '/api/finance/rate-books*',
    'finance.rates.read',
    'finance.rates.write',
    'finance.rates.approve',
    'finance.rates.margin',
    'finance.rates.export',
    'finance.rates.import',
    'finance.rates.bulk',
    'finance.rates.support',
    'finance.rates.legal_hold',
    'finance.rates.kill_switch',
    'finance.rates.event_replay',
    'csrf_required_on_mutations',
    'idempotency_required_on',
    'stale_write_version_guards',
    'tenant_isolation',
    'redaction_before_frontend_response_shaping',
    'rate_limits',
    'stable_route_safe_errors',
    'forbidden',
    'missing_company_scope',
    'csrf_missing',
    'idempotency_missing',
    'stale_version',
    'cross_company_access',
    'restricted_field_denial',
    'rate_limit',
    'kill_switch_denial'
)

foreach ($marker in $markers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in @(
    'Rates Task 29 middleware and security hardening route impact',
    '/api/finance/rates*',
    '/api/finance/rate-books*',
    'CSRF missing',
    'idempotency missing',
    'fail closed'
)) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 29 - Implement Middleware And Security Hardening*") {
    throw "Task 29 still present in rates.md"
}

Write-Host "Rates Task 29 security hardening check passed."
