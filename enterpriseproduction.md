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
- [ ] Configure the customer-facing `/tms` `Push to STLoads` and `Queue to STLoads` buttons to automatically call the Saber backend push/queue flow and send the load to exactly `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`; this is the only allowed STLoads Code Engine target for Saber Launch TMS production push behavior.
- [ ] Fail closed if the configured STLoads target is missing, different, or ambiguous. Do not fall back to another Code Engine app, local STLoads URL, demo endpoint, staging endpoint, environment default, Feature Library route, or direct customer browser navigation.
- [ ] Add backend startup/config validation for the STLoads target so production startup or push initialization fails if the configured URL is not exactly `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`.
- [ ] Treat the STLoads target URL as provider configuration and implementation evidence, not normal customer-facing copy; customer-visible text should say `STLoads` or `Saber load board`, not expose the Code Engine URL.
- [ ] Show only customer-safe STLoads posting states and actions: `Ready to post`, `Missing broker contact`, `Missing bid number`, `Push to STLoads`, `Queue to STLoads`, `Push failed`, `Retry/requeue`, `Posted`, `Withdraw`, and `Close`.
- [ ] Gate push and queue actions behind authenticated Saber session, active Starter/Saber Launch entitlement, company scope, broker readiness, CSRF, idempotency, STLoads readiness, broker contact, and bid number checks.
- [ ] Keep normal customers away from raw STLoads provider payloads, webhook internals, direct `/load-boards`, direct `/loads`, Feature Library, provider credentials, internal posting ids, stack traces, SQL, margin, cost, and admin-only recovery controls.
- [ ] Surface push failures with stable customer-safe error labels and a retry/requeue path that preserves audit evidence and does not duplicate posted loads.
- [ ] Do not show `Posted` optimistically. `Posted` may render only after the Saber backend receives durable success evidence from the configured STLoads target or a verified STLoads reconciliation result; unknown or delayed confirmation must remain customer-safe as `Queue to STLoads`, `Ready to post`, `Push failed`, or `Needs update`.
- [ ] Support customer-safe withdraw and close actions for posted Starter-created loads, with company-scoped audit evidence and safe success/failure copy.
- [ ] Update `apiroutes.md` with the `/tms` Push panel contract and every API route touched, including stable errors, audit evidence, redaction rules, and forbidden customer-visible internals.
- [ ] Add focused backend, frontend, and end-to-end coverage proving the `/tms` button calls the Saber backend, the backend targets only the exact STLoads Code Engine URL, direct browser navigation is not used, wrong-target config fails closed, and readiness states, push, queue, failure, retry/requeue, posted, withdraw, close, tenant isolation, forbidden internals, entitlement gating, CSRF, idempotency, and `/tms` rendering work.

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

### Batch 21 - Starter How To Use Guide

- [ ] Add a customer-facing `How to use Saber Launch` section inside `/tms` with explicit instructions for first-time startup brokers.
- [ ] Cover the required beginner workflow in plain language: confirm broker readiness, configure rates, build a load, estimate mileage, review required documents, create the load, push or queue to STLoads, track status, upload/attach documents, resolve follow-ups, download/export the packet, and contact support.
- [ ] Include short step-by-step task cards with clear completion states: `Not started`, `Ready`, `Needs attention`, `Complete`, and `Unavailable`.
- [ ] Add contextual help inside the Build, Loads, Push, Tracking, Documents, Tasks, Rates, Settings, Plan, and Support panels that links back to the relevant How To step without exposing internal routes.
- [ ] Show exactly what information the user needs before starting: broker legal name, MC number, broker authority confirmation, BOC-3, FMCSA profile confirmation, KYC certification, pickup and delivery addresses, customer reference, equipment, commodity, weight, dates, rate settings, and broker contact.
- [ ] Include customer-safe examples for one complete load lifecycle from draft to posted, booked, in progress, delivered, document packet ready, and closed.
- [ ] Add support instructions for blocked states: missing broker contact, missing bid number, failed push, stale tracking, missing document, upload scan issue, trial expired, billing unavailable, mileage unavailable, and settings unavailable. Production support email must be `development@sabertechlogistics.com`.
- [ ] Keep the guide action-oriented and product-native; do not expose raw API route names, provider payloads, webhook language, database terms, Stripe ids, price ids, Feature Library, direct `/loads`, direct `/load-boards`, direct `/documents`, direct `/tasks`, admin links, IBM routes, Docker actions, commits, git pushes, deployment behavior, SQL, stack traces, margin, cost, or carrier-private notes.
- [ ] Back the guide with a customer-safe route or static in-shell model that can be tested. If a backend route is added, it must require authenticated Saber session and company scope and return only Starter guide content.
- [ ] Update `apiroutes.md` with the How To route/shell contract, stable states, forbidden internals, and audit/observability expectations.
- [ ] Add focused frontend and backend coverage proving every guide step renders, every linked panel target exists, blocked-state instructions are customer-safe, no forbidden internal copy appears, and the guide works on mobile and desktop.

### Batch 22 - Starter Clean Surface And Navigation Polish

- [ ] Reshape `/tms` into a clean startup-broker workflow with obvious first-screen paths: `Start here`, `Build load`, `Loads`, `Push`, `Track`, `Documents`, `Follow-ups`, `Rates`, `Settings`, `Plan`, `Support`, and `How to use`.
- [ ] Keep the first screen focused on current work: readiness blockers, open follow-ups, recent loads, next best action, and plan/billing status.
- [ ] Remove or relabel any customer-visible copy that sounds internal, provisional, route-backed, backend-confirmed, checklist-only, mutation-state, source-of-truth, Feature Library, enterprise, admin, provider, webhook, route contract, fake/demo, IBM, Docker, deployment, or implementation-specific.
- [ ] Make all empty, loading, failure, success, retry, disabled, and partial states customer-safe, specific, and actionable.
- [ ] Add consistent action labels across panels: `Build load`, `Save settings`, `Estimate mileage`, `Create load`, `Push to STLoads`, `Queue to STLoads`, `Retry`, `Upload document`, `Download packet`, `Mark done`, `Contact support`, and `Manage plan`.
- [ ] Ensure every panel has a clear primary action, secondary action, disabled reason, and next action when blocked.
- [ ] Verify the customer shell does not link to or reveal direct `/loads`, `/load-boards`, `/tracking`, `/documents`, `/tasks`, `/dashboard`, Feature Library, admin, operations, finance, carrier-private, provider, IBM, Docker, commit, git push, or deployment surfaces.
- [ ] Add responsive layout checks for mobile, tablet, and desktop so tabs, cards, forms, packet export, upload controls, status rows, and action bars do not overlap or truncate important text.
- [ ] Add accessibility coverage for keyboard navigation, focus order, headings, labels, live regions, disabled states, error summaries, upload controls, and status updates.
- [ ] Update `apiroutes.md` with any route or shell changes made during surface polish and add focused frontend tests for navigation, copy, forbidden internals, responsive layout markers, and accessibility markers.

### Batch 22A - Starter Navigation Wiring And Button Audit

- [ ] Audit every customer-visible `/tms` button, tab, link, card CTA, retry action, empty-state action, disabled action, inline help link, support link, billing link, packet export action, upload action, push action, tracking refresh, follow-up action, close action, withdraw action, and logout action.
- [ ] Every enabled action must go somewhere real: switch to an existing Starter panel, call an implemented Starter API route, open a safe in-shell drawer/modal, trigger browser packet export, start Stripe checkout/portal through the Saber backend, send a support mailto to `development@sabertechlogistics.com`, or show a customer-safe confirmation.
- [ ] Every disabled action must explain why it is disabled and provide the next safe action, such as complete settings, add broker contact, add bid number, estimate mileage, create load, choose a load, upload required document, retry later, manage plan, or contact support.
- [ ] Every retry action must retry the correct failed operation only once per click and must preserve idempotency for mutations; retries must not duplicate load creation, push posting, uploads, follow-ups, checkout sessions, or audit events.
- [ ] Every post-action state must land in a clear place: after create, show the Starter load workspace; after push/queue, show Push status; after document upload, show Documents Lite; after follow-up completion, show Follow-ups; after settings/rates save, remain on the panel with saved state; after checkout/portal return, refresh Plan; after support action, show contact confirmation.
- [ ] Buttons that are intentionally non-navigation, such as tabs or in-shell selectors, must have clear active state, keyboard behavior, and focus management.
- [ ] Customer-visible links must never navigate to direct `/loads`, `/load-boards`, `/tracking`, `/documents`, `/tasks`, `/dashboard`, Feature Library, admin, operations, finance, carrier-private, provider, IBM, Docker, commit, git push, deployment, raw STLoads Code Engine URL, raw API route, or browser-exposed backend internals.
- [ ] Add automated frontend coverage that enumerates all `/tms` buttons/links/CTAs, asserts each has an allowed handler or safe href, asserts disabled actions include a reason/next action, and asserts no forbidden href or raw internal route appears.
- [ ] Add browser smoke coverage on desktop and mobile that clicks through every Starter navigation target and primary/secondary action at least once using safe test data, verifying no blank panels, dead buttons, overlapping controls, duplicate submissions, or broken back/forward behavior.
- [ ] Update `apiroutes.md` with the navigation wiring contract, allowed destinations, disabled-state behavior, post-action destinations, and forbidden customer-visible routes.

### Batch 23 - Starter End-To-End Workflow Closure

- [ ] Ensure a normal customer can complete the full production workflow from `/tms` without leaving the Starter shell: readiness setup, rates setup, build load, create load, push/queue, track, upload documents, resolve follow-ups, export packet, close/withdraw where applicable, and manage plan/support.
- [ ] Add a Starter-created load workspace or detail drawer inside `/tms` so each load has one customer-safe place for summary, route, rate, Push, Tracking, Documents, Tasks Lite, packet export, support notes, and safe lifecycle history.
- [ ] Preserve company-scoped data and Starter-created-load filtering throughout the workflow; no cross-company rows, no demo rows, no fake rows, and no direct enterprise workspace dependency for normal customers.
- [ ] Add customer-safe recovery for interrupted work: browser draft recovery before create, idempotent create retry, push retry/requeue, upload retry, tracking refresh retry, settings save retry, rates save retry, checkout retry, and support fallback.
- [ ] Add customer-safe audit/observability events for guide viewed, readiness completed, rate saved, mileage estimated, load created, push queued, push posted, push failed, tracking viewed, document uploaded, packet exported, follow-up completed, support opened, and checkout started.
- [ ] Verify every mutation has authenticated Saber session, company scope, entitlement where required, CSRF, idempotency, stable errors, audit evidence, and redaction.
- [ ] Verify every read route has authenticated Saber session, company scope, stable unavailable states, safe partial failure behavior, and no sensitive internals.
- [ ] Update `apiroutes.md` with the complete end-to-end route map and add backend/frontend tests for the full happy path, blocked path, retry path, and forbidden-internal path.

### Batch 24 - Starter Production Operations And Launch Gate

- [ ] Add a final Starter launch checklist covering environment variables, database migrations, Stripe billing configuration, SAFER/FMSCA broker validation configuration, STLoads credentials, STLoads production target `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`, email/support routing through `development@sabertechlogistics.com`, file upload/scanning/storage configuration, observability, error monitoring, backups, and rollback.
- [ ] Add an operator runbook for Starter Push incidents: disable push safely, verify the configured STLoads target, inspect redacted push audit evidence, retry/requeue safely, withdraw/close safely, contact STLoads support, communicate customer-safe status through `development@sabertechlogistics.com`, and restore service without changing the production Code Engine target.
- [ ] Add a production seed/data policy: normal tenants must never receive demo loads, fake documents, fake status rows, fake push states, fake tracking events, fake tasks, or fake billing data.
- [ ] Add a live smoke-test script or documented manual smoke run for `/tms`: sign in, confirm plan/trial, complete readiness/settings, estimate mileage, create a load, view summary, push/queue, view tracking, upload a document, export packet, complete a follow-up, manage plan, open support, and log out.
- [ ] Add regression checks that forbidden customer-visible terms do not appear in `/tms`: raw API labels, provider payload, webhook, stack trace, SQL, Stripe secret, price id, internal entitlement, Feature Library, direct `/loads`, direct `/load-boards`, direct `/documents`, direct `/tasks`, IBM, Docker, commit, git push, deployment, margin, cost, carrier-private note, admin, enterprise-only task, and route contract.
- [ ] Add performance checks for initial `/tms` load, panel switching, created-load summary, upload controls, packet export, and mobile rendering under production-like data.
- [ ] Add final acceptance criteria: backend Starter tests pass, frontend Starter tests pass, browser smoke passes on mobile and desktop, route docs are current, no forbidden internals appear, payment/trial gate works, push and document mutations are idempotent, and support fallback is visible.
- [ ] Record production-release status in `enterpriseproduction.md` only after the full workflow is implemented and verified; do not mark the Starter package production-ready while any Batch 17-24 item remains incomplete.
