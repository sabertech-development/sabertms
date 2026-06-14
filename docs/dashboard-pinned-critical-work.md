# Dashboard Pinned Critical Work

Task 80 adds manager-owned critical work pins to Dashboard records.

## Scope

- Browser route: `/dashboard`
- New mutation route: `POST /api/dashboard/actions/pin`
- Changed response routes: `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/stream`, and `GET /api/dashboard/records/:record_kind/:record_id`
- Migration: `backend/migrations/0360_dashboard_pinned_critical_work.sql`

## Contract

Pins apply to Dashboard loads, tasks, and exceptions. A pin requires a source record kind, source record id, reason, owner email, audit reference, and optional expiration timestamp. The backend requires an authenticated Saber session, company scope, Dashboard CSRF, idempotency key, the Dashboard action rate-limit bucket, and Dashboard admin permission.

Active pins are returned as `pinned_critical_work` on the row and in the top-level Dashboard response. Expired pins are marked removed before active pins are read, so expired pins do not remain visible across refreshes, role modes, filters, or handoff views.

## Safety

Pins are company-scoped, source-record scoped, and owner validated against the same company. Unauthorized users receive the existing Dashboard forbidden response. The browser keeps pinned load rows visible across local load filters and shows the pin reason in the inspector. Pin audit uses operation `inspector_pin` on `POST /api/dashboard/actions/pin` with source kind, source id, owner, expiration state, and audit reference.

This task adds no IBM deployment route, STLoads mutation route, build step, commit, deploy, or git push.
