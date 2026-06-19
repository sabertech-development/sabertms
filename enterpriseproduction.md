# Enterprise Production Tasks

This file is planning scope for Saber TMS production readiness across the customer shell, operations, loads, and related product surfaces. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

Command Center scope is frozen as of 2026-06-12. The freeze evidence is `docs/command-center-scope-freeze.md`; Command Center feature changes after this point require production-blocker, security, stenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, or live-stability classification.

Search scope is frozen as of 2026-06-13. The freeze evidence is `docs/search-scope-freeze.md`; Search feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, or live-stability classification.

Dashboard scope is frozen as of 2026-06-16. The freeze evidence is `docs/dashboard-scope-freeze.md`; Dashboard feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, visual-regression, accessibility, or live-stability classification.

Tasks scope is frozen as of 2026-06-16. The freeze evidence is `docs/tasks-scope-freeze.md`; Tasks feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, import, queue-workflow, compliance, migration-checksum, rollback, STLoads-safety, or live-stability classification.

Load Boards scope is frozen as of 2026-06-16. The freeze evidence is `docs/loadboards-scope-freeze.md`; Load Boards feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, webhook, provider-boundary, compliance, migration-checksum, rollback, STLoads-safety, visual-regression, accessibility, or live-stability classification.

Loads scope is frozen as of 2026-06-17. The freeze evidence is `docs/loads-scope-freeze.md`; Loads feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, concurrency, data-loss, audit, export, import, document, tracking, accounting, STLoads-safety, compliance, migration-checksum, rollback, visual-regression, accessibility, performance, or live-stability classification.

Starter TMS Build Load / New Load workflow scope is frozen as of 2026-06-18. The freeze evidence is `docs/starter-tms-scope-freeze.md`; Build Load workflow changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, subscription-enforcement, data-loss, audit, observability, redaction, compliance, provider-boundary, migration-checksum, rollback, visual-regression, accessibility, responsive-layout, no-overlap, or live-stability classification. Later Starter product-shell tasks remain outside this Build Load workflow freeze until separately completed.

Loads planning coverage note:
- Loads is complete at the planning level and should not receive more Loads planning tasks unless implementation exposes a concrete production gap.
- Covered areas: real route-backed lifecycle, detail page, stops, carrier assignment, rate confirmation, accessorials, exceptions, appointments, generated documents, bulk operations, conflict handling, visibility/redaction, financial readiness, tracking readiness, STLoads readiness, audit timeline, filters/search, export review, route failure matrix, visual contract, templates, draft recovery, amendments, cancellation, closeout, reference governance, commodity/equipment validation, customer/facility rules, messaging/notifications, claims/OS&D, retention/legal hold, analytics, import quality, customer portal contract, tablet check, and final production gate.
- Do not add duplicate Loads tasks for these items; continue by implementing existing Loads defects or adding only newly discovered defects.
- Loads scope is now frozen by the separate Loads freeze decision. New Loads work must be classified under the freeze exception categories above before it is added.

## Starter TMS Production Readiness Tasks

These tasks cover the remaining work required before the Starter TMS customer shell can be considered production-ready. Complete each item end to end, remove the item when it is complete, update `apiroutes.md` with every browser/API route touched, and run focused frontend/backend tests for the item. Do not expose hidden Feature Library routes to normal customers unless the task explicitly enables a customer-safe handoff. Batches 01-08 make the Build Load / New Load workflow production-ready; Batches 09-16 cover the surrounding sellable Starter TMS product shell.

### Two-Hour Starter Production Gate

- [ ] Treat the currently implemented Saber Starter package as production-safe only for Build Load, Rates, Settings, Plan, checklist packet, document retention policy, support/team/account panels, created-load summary, and read-only lifecycle status.
- [ ] Do not market or label the current package as a full starter TMS until customer-facing Push, Tracking Lite, Documents Lite uploads, and Tasks Lite are implemented and verified.
- [ ] Add a customer-safe Push status panel or launch blocker inside `/tms` before production release. Minimum two-hour-safe version may be read-only or support-routed, but it must not expose raw STLoads payloads, webhook internals, direct `/load-boards`, direct `/loads`, provider credentials, Feature Library, stack traces, SQL, margin, or cost.
- [ ] Label the current lifecycle panel accurately as read-only lifecycle or Tracking Lite preview until ETA, check call note, `Needs update`, and customer-safe next action are hydrated from real tracking/status evidence.
- [ ] Keep Documents labeled as checklist/packet/retention only until uploads are built. Do not imply `Upload POD`, `Upload rate confirmation`, `Upload lumper receipt`, `Upload scale ticket`, scan state, or attached-file packet export exists while `document_uploads` remain disabled.
- [ ] Add a simple customer-safe Open Follow-ups panel or production blocker before release. The two-hour-safe version may derive read-only follow-ups from existing safe states, but must not expose enterprise Tasks, `/tasks`, internal queue names, SLA policies, automation payloads, provider payloads, Feature Library, stack traces, SQL, margin, cost, or carrier-private notes.
- [ ] Confirm `/api/starter-tms` router still exposes only intended Starter routes and does not mount direct enterprise Push, Tracking, Documents, Tasks, Loads, Load Boards, Feature Library, admin, IBM, Docker, deployment, or provider-internal surfaces for normal customers.
- [ ] Run and record focused verification before release: `cargo test -p broker-backend starter -- --nocapture`, `cargo test -p broker-frontend starter -- --nocapture`, plus one browser smoke test of `/tms` for build-load, plan gating, settings readiness, created-load summary, lifecycle panel, checklist packet, and absence of forbidden internal links/copy.
- [ ] If the two-hour gate ships before Batches 17-20 are complete, release copy must say `Saber Launch Starter v1` or equivalent and promise only: create loads, estimate mileage, configure broker readiness/rates/settings, generate a basic freight packet, view created loads, view read-only lifecycle, and manage account/support/plan safely.

### Batch 17 - Starter Push to STLoads

- [ ] Expose a customer-safe Push panel inside `/tms` for Starter-created loads without reopening the completed Feature Library separation.
- [ ] Show only customer-safe STLoads posting states and actions: `Ready to post`, `Missing broker contact`, `Missing bid number`, `Push to STLoads`, `Queue to STLoads`, `Push failed`, `Retry/requeue`, `Posted`, `Withdraw`, and `Close`.
- [ ] Gate push and queue actions behind authenticated Saber session, active Starter/Saber Launch entitlement, company scope, broker readiness, CSRF, idempotency, STLoads readiness, broker contact, and bid number checks.
- [ ] Keep normal customers away from raw STLoads provider payloads, webhook internals, direct `/load-boards`, direct `/loads`, Feature Library, provider credentials, internal posting ids, stack traces, SQL, margin, cost, and admin-only recovery controls.
- [ ] Surface push failures with stable customer-safe error labels and a retry/requeue path that preserves audit evidence and does not duplicate posted loads.
- [ ] Support customer-safe withdraw and close actions for posted Starter-created loads, with company-scoped audit evidence and safe success/failure copy.
- [ ] Update `apiroutes.md` with the `/tms` Push panel contract and every API route touched, including stable errors, audit evidence, redaction rules, and forbidden customer-visible internals.
- [ ] Add focused backend and frontend coverage for readiness states, push, queue, failure, retry/requeue, posted, withdraw, close, tenant isolation, forbidden internals, entitlement gating, CSRF, idempotency, and `/tms` rendering.

### Batch 18 - Starter Tracking Lite

- [ ] Expose a customer-safe tracking panel inside `/tms` for Starter-created loads without exposing enterprise Tracking or internal provider status names.
- [ ] Show only Starter-safe lifecycle labels and fields: `Created`, `Submitted`, `Booked`, `In progress`, `Delivered`, `Needs update`, `ETA`, `Check call note`, and `Customer-safe next action`.
- [ ] Map existing load lifecycle, STLoads posting, booking, dispatch, delivery, ETA, and check-call evidence into the Starter-safe labels server-side or through a clearly tested frontend adapter.
- [ ] Hide raw internal status names, provider payloads, webhook payloads, tracking provider ids, driver-private contact data, carrier-private notes, stack traces, SQL, direct `/tracking`, direct `/loads`, Feature Library, and enterprise Tracking controls.
- [ ] Render missing, stale, and partial tracking evidence as `Needs update` with a customer-safe next action instead of exposing internal exception names.
- [ ] Update `apiroutes.md` with the `/tms` Tracking Lite contract and every API route touched, including stable errors, audit evidence, redaction rules, and forbidden customer-visible internals.
- [ ] Add focused backend and frontend coverage for each safe lifecycle label, ETA, check-call note, next action, partial data, missing data, delivered state, tenant isolation, entitlement gating, forbidden internals, and `/tms` rendering.

### Batch 19 - Starter Documents Lite

- [ ] Move Starter Documents from checklist/packet-only toward upload-later support while keeping uploads customer-safe and attached only to Starter-created loads.
- [ ] Support the minimum document upload intents: `Upload POD`, `Upload rate confirmation`, `Upload lumper receipt`, `Upload scale ticket`, and `Attach to Starter-created load`.
- [ ] Add a customer-safe scan state for uploaded Starter documents without exposing malware provider payloads, storage keys, signed URL internals, queue internals, or enterprise Documents controls.
- [ ] Preserve the existing browser-generated packet flow and add `Download/export packet` once uploaded or checklist documents are attached to the Starter-created load.
- [ ] Enforce authenticated Saber session, active Starter/Saber Launch entitlement, company scope, Starter-created load ownership, file validation, CSRF, idempotency where mutations apply, audit evidence, and safe retention rules.
- [ ] Keep normal customers away from direct `/documents`, direct `/loads`, raw storage routes, provider credentials, internal file ids beyond safe references, Feature Library, stack traces, SQL, margin, cost, legal hold controls, delete/restore admin controls, and enterprise document queues.
- [ ] Update `apiroutes.md` with the `/tms` Documents Lite contract and every API route touched, including stable errors, scan states, retention behavior, audit evidence, redaction rules, and forbidden customer-visible internals.
- [ ] Add focused backend and frontend coverage for upload intents, attachment to Starter-created loads, scan states, packet export, tenant isolation, file validation, entitlement gating, CSRF/idempotency, forbidden internals, and `/tms` rendering.

### Batch 20 - Starter Tasks Lite

- [ ] Add simple Starter follow-ups inside `/tms` without exposing enterprise Tasks, task queues, automation controls, bulk actions, escalation routing, or internal work-management surfaces.
- [ ] Support only the Starter-safe follow-up types: `Missing document`, `Check call`, `Push failed`, `Customer update`, and `Carrier follow-up`.
- [ ] Generate or display follow-ups from Starter-safe document, tracking, push, customer update, and carrier follow-up evidence for Starter-created loads.
- [ ] Allow customer-safe completion or dismissal only where the underlying Starter workflow supports it, with company-scoped audit evidence and stable success/failure labels.
- [ ] Hide direct `/tasks`, direct `/loads`, enterprise task ids, internal queue names, SLA policies, automation payloads, provider payloads, stack traces, SQL, Feature Library, admin controls, margin, cost, and carrier-private notes.
- [ ] Update `apiroutes.md` with the `/tms` Tasks Lite contract and every API route touched, including stable errors, audit evidence, redaction rules, and forbidden customer-visible internals.
- [ ] Add focused backend and frontend coverage for each Lite follow-up type, generated/displayed evidence, complete/dismiss behavior, tenant isolation, entitlement gating, forbidden internals, and `/tms` rendering.
