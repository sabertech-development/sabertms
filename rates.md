# Rates Enterprise Production Backlog

## Purpose

Bring `/rates` from a route-backed scaffold to a production-ready enterprise pricing workspace. Work must be completed as real frontend, backend, middleware, database, route-documentation, and targeted-check implementation. Do not add fake/demo business rows. Do not expose raw API copy, SQL, stack traces, tokens, credentials, route internals, provider payloads, unauthorized tenant data, cost, buy-rate, margin, or carrier-pay values.

## Completion Rules

- Complete tasks in order unless the user explicitly reprioritizes.
- Remove a task only after implementation and targeted verification pass.
- Record every browser route and API route touched, added, changed, or confirmed in `apiroutes.md`.
- Use route-backed data only; no local-only business rows or fake pricing.
- Preserve tenant boundaries, authenticated session requirements, permissions, CSRF, idempotency, stale-write guards, audit, redaction, stable errors, rate limits where required, and support-safe diagnostics.
- Do not run broad builds, full suites, deploys, commits, pushes, or IBM work unless explicitly approved.

## Current Known Surface

- Browser route: `/rates`
- Current read API: `GET /api/finance/rates`
- Existing intended finance-rates API family:
  - `GET /api/finance/rates`
  - `GET /api/finance/rates/:rate_id`
  - `POST /api/finance/rates`
  - `PATCH /api/finance/rates/:rate_id`
  - `POST /api/finance/rates/import/validate`
  - `POST /api/finance/rates/import`
  - `GET /api/finance/rates/export`
- Current core permissions:
  - `finance.rates.read`
  - `finance.rates.write`
  - `finance.rates.approve`
  - `finance.rates.margin`
  - `finance.rates.export`

## Tasks
