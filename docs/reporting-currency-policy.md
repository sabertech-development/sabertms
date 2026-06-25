# Reporting Multi-Currency Accounting Policy Coverage

Task 41 adds reporting visibility for accounting currency policy.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/currency-policy`

## Accounting Contract

The currency policy contract defines USD-only, supported multi-currency, unsupported-currency, mixed-currency blocked, FX snapshot-required, FX source missing, and historical rate snapshot-required states. Reports and exports do not mix currencies silently.

## FX Evidence

When multi-currency is supported, report output preserves FX source, FX timestamp, conversion policy, rounding policy, historical rate snapshot, base currency, transaction currency, and converted amount where policy allows.

## Fail-Closed Behavior

Unsupported currency, mixed currency, or missing FX evidence fails closed with stable states and audit events instead of ambiguous totals. CSV, XLSX, PDF, statement, and sync report surfaces keep the currency policy state export-safe.

## Targeted Evidence

- `scripts/reporting-task41-currency-policy-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_41_currency_policy`
