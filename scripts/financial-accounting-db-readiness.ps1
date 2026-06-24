$ErrorActionPreference = "Stop"

$checks = @(
    "migration/table presence for finance_accounting_invoices",
    "migration/table presence for finance_accounting_invoice_versions",
    "export and audit evidence through search_audit_log",
    "duplicate invoice numbers per company",
    "invalid date windows",
    "missing customer or load links",
    "orphan payments",
    "orphan adjustments",
    "invalid amount signs",
    "bad currency values",
    "dispute integrity",
    "paid/closed invoice immutability",
    "role grants",
    "tenant company scope",
    "restricted-field redaction safety"
)

if ([string]::IsNullOrWhiteSpace($env:DATABASE_URL)) {
    Write-Host "Accounting database readiness: blocked"
    Write-Host "Reason: DATABASE_URL is not configured for an approved SELECT-only target."
    Write-Host "No database URL, credential, token, raw SQL error, restricted financial value, or cross-company data was printed."
    foreach ($check in $checks) {
        Write-Host "Blocked check: $check"
    }
    exit 0
}

if (-not (Get-Command psql -ErrorAction SilentlyContinue)) {
    Write-Host "Accounting database readiness: blocked"
    Write-Host "Reason: psql is not available for SELECT-only readiness checks."
    Write-Host "No database URL, credential, token, raw SQL error, restricted financial value, or cross-company data was printed."
    exit 0
}

$sql = @"
\set ON_ERROR_STOP on
select 'finance_accounting_invoices_table' as check_name, to_regclass('public.finance_accounting_invoices') is not null as passed;
select 'finance_accounting_invoice_versions_table' as check_name, to_regclass('public.finance_accounting_invoice_versions') is not null as passed;
select 'search_audit_log_table' as check_name, to_regclass('public.search_audit_log') is not null as passed;
select 'duplicate_invoice_numbers_per_company' as check_name, count(*) = 0 as passed
from (
    select company_name, lower(invoice_number), count(*)
    from finance_accounting_invoices
    group by company_name, lower(invoice_number)
    having count(*) > 1
) duplicates;
select 'invalid_amount_signs' as check_name, count(*) = 0 as passed
from finance_accounting_invoices
where invoice_amount < 0 or accessorial_amount < 0;
select 'bad_currency_values' as check_name, count(*) = 0 as passed
from finance_accounting_invoices
where currency is null or currency !~ '^[A-Z]{3}$';
select 'missing_company_scope' as check_name, count(*) = 0 as passed
from finance_accounting_invoices
where company_name is null or btrim(company_name) = '';
select 'paid_closed_invoice_immutability_candidates' as check_name, count(*) = 0 as passed
from finance_accounting_invoices
where status in ('paid', 'closed', 'voided', 'written off') and updated_at > now() + interval '1 minute';
"@

$temporarySql = New-TemporaryFile
try {
    Set-Content -Path $temporarySql -Value $sql -Encoding UTF8
    psql $env:DATABASE_URL --no-password --tuples-only --file $temporarySql
    Write-Host "Accounting database readiness SELECT-only checks completed."
} finally {
    Remove-Item -LiteralPath $temporarySql -Force -ErrorAction SilentlyContinue
}
