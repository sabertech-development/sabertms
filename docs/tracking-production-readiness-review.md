# Tracking Production Readiness Review

This review is an executable release gate for the Saber TMS Tracking tab. It is backed by `scripts/tracking-production-readiness-check.ps1` and backend test `tracking_production_readiness_review_has_executable_release_gate`.

STLoads remains the loadboard of record.

## Required Route Evidence

The release review must verify these route families are documented, tested, authenticated, company scoped, permission checked, observable, and rollback-safe:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking/dashboard`

## No Demo Or Placeholder Data

No demo data is allowed in the Tracking tab, Tracking API responses, map state, inspector state, exports, smoke fixtures used as production evidence, or customer-facing update workflows.

Production readiness is blocked by demo data, fake map points, placeholder ETA values, synthetic GPS positions, fabricated tracking records, fake customer messages, fake contacts, or browser-invented tracking rows.

The Tracking UI must use returned loadboard and tracking data only. Empty, loading, denied, degraded, stale, conflict, and error states must be explicit state views, not hidden fake rows.

## Required Evidence

- Backend tracking tests pass with `cargo test -p broker-backend --bin broker-backend tracking_`.
- Frontend tracking route uses real API data and has no demo tracking rows.
- Smoke tests cover authenticated UI load, company-scoped reads, check-call, ETA, exception resolution, GPS retry, and unauthenticated denial.
- Tenant isolation tests cover cross-company reads and writes.
- Permission tests cover read, export, check-call, ETA, location, milestone, exception, customer update, retry, map, contact, audit, and admin paths.
- Observability covers route logs, metrics, alerts, owners, and runbook references.
- Rollback evidence covers tracking migration rollback SQL, verification script, backup identifier, restore behavior, and irreversible-step classification.
- `apiroutes.md` is current for implemented and planned Tracking routes.

## Signoff Requirements

Production readiness requires:

- engineering signoff for code, tests, route contracts, CSRF, idempotency, stale-write handling, and audit evidence
- operations signoff for operator workflows, smoke checks, runbook, post-deploy monitoring, and incident response
- database signoff for migrations, rollback, query indexes, backup/restore, and tenant-scope query safety
- security signoff for permissions, privacy, redaction, customer visibility, contact data, coordinates, and audit safety
- business signoff for dispatcher/tracking workflow correctness and accepted residual risk

Each signoff must name owner, date, environment, commit, migration set, route evidence, test output, remaining risks, and release decision.

## Release Blockers

The Tracking tab is release blocked if any required signoff is missing, if any Tracking route lacks auth/company-scope/permission coverage, if observability or rollback evidence is missing, if no-demo verification fails, if route documentation is stale, if smoke checks fail, if cross-company data can leak, or if customer-visible content can expose restricted data.
