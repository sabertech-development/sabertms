# Reporting Reconciliation And Trust Indicators

Reporting trust indicators give operators a business-readable signal for whether report data is fresh, reconciled, partial, stale, or suspect.

## Routes

- `GET /api/finance/reports/reconciliation` returns company-scoped trust summary across recent report runs.
- `GET /api/finance/reports/runs/:run_id` includes per-run trust metadata under `trust`.

## Fields

Trust output includes last reconciled timestamp, source freshness, row count, variance warnings, source cutoff, confidence state, and support-safe details. Warning values include stale data, partial source availability, and reconciliation drift.

## Safety

The trust response is business-readable. It does not expose raw SQL, stack traces, query plans, provider payloads, credentials, database URLs, or cross-company data.
