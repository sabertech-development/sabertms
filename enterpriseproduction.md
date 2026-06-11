# Enterprise Production Operations Tasks

This file is planning scope for the Saber TMS Operations tab. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

1. [ ] Add live LTL browser smoke coverage.
   - Add a post-build smoke pass that clicks through `/ltl-orders` and `/ltl-orders/new` without serving the app locally.
   - Verify tabs, filters, selection, inspector sections, create flow, action buttons, exports, print flows, degraded states, empty states, and permission-denied states.
   - Capture failures as actionable route or UI defects instead of silent no-op buttons.
   - Add smoke evidence to the production release checklist and keep it aligned with IBM Code Engine deployment behavior.
   - Update `apiroutes.md` only when smoke coverage reveals route changes.

