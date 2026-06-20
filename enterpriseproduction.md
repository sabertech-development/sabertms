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

## Unified Saber TMS Open Shell Tasks

These tasks replace the Starter-specific shell plan with one enterprise-grade Saber TMS shell. Saber Launch is a plan/entitlement level inside the same product, not a different or less mature product. Complete one batch at a time in file order. Remove each batch only after implementation is complete, `apiroutes.md` documents every browser/API route touched, targeted tests are updated and passing, and the verification result is recorded in the final handoff. In this phase, the full customer-facing TMS product surface must be open in `/tms` for review; feature gating will be added in a later pass after the business decides what belongs in each plan. The `/tms` product inventory must be derived from the registered enterprise route surface in `frontend/src/app.rs`, not from a hand-written shortlist. Do not expose admin, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, or git push behavior to normal customers.

### Batch 20 - Enterprise Load Creation And Current Loads

- [ ] Move the existing load creation workflow into the unified enterprise shell as `New Load`, using a clean guided wizard with steps for `Customer`, `Route`, `Freight`, `Documents`, `Rate`, and `Review & Create`.
- [ ] Preserve the existing production requirements for broker KYC, MC authority, FMCSA profile, BOC-3, Places autocomplete, mileage estimation, document selection, rates, freight packet readiness, and STLoads readiness.
- [ ] Add `Current Loads` as a first-class enterprise shell panel listing created loads with reference, origin, destination, equipment, status, mileage, rate readiness, document readiness, last updated time, and customer-safe actions.
- [ ] Add persistent `Start new load`, `Create another load`, `Open`, `Edit draft`, `Generate packet`, `Push to STLoads`, and `Track status` actions where eligible.
- [ ] Ensure starting another load resets only the active draft while preserving company settings, entitlements, KYC state, created load history, parties, assets, rates, and documents.
- [ ] Keep STLoads push fail-closed unless the configured target is exactly `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`.
- [ ] Update `apiroutes.md` with every load creation, draft, current-loads, mileage, packet, and STLoads route touched.
- [ ] Add or update targeted frontend/backend tests for wizard navigation, validation blockers, draft recovery, multiple load creation, current-load actions, STLoads target validation, redacted errors, and tenant isolation.
- [ ] Run the targeted load workflow tests and record the pass/fail result before removing this batch.

### Batch 21 - Shippers, Carriers, And Assets Modules

- [ ] Add `Shippers`, `Carriers`, and `Assets` as first-class modules in the unified shell, not Starter-lite substitutes.
- [ ] Shippers must support company-scoped read/write for shipper name, facility/location, contact, phone/email, recurring lane notes, pickup instructions, delivery instructions, and account-safe notes.
- [ ] Carriers must support company-scoped read/write for carrier name, contact, phone/email, MC/DOT, authority readiness, insurance readiness, factoring/payment notes, preferred lanes, and assignment notes.
- [ ] Assets must support company-scoped read/write for asset type, asset identifier, ownership/availability state, equipment category, capacity notes, compliance readiness, and load assignment notes.
- [ ] Connect shipper, carrier, and asset selections to `New Load`, `Current Loads`, rates, documents, and freight packet context through customer-safe state and APIs.
- [ ] Prevent these modules from exposing enterprise admin, provider, accounting, raw integration, or internal Feature Library builder screens.
- [ ] Update `apiroutes.md` with every shipper, carrier, asset, and load-assignment route touched.
- [ ] Add or update targeted frontend/backend tests for create/read/update flows, assignment into a load draft, tenant isolation, open-review states, redacted failures, and blocked internal routes.
- [ ] Run the targeted shipper/carrier/asset tests and record the pass/fail result before removing this batch.

### Batch 22 - Rates, Documents, And Freight Packet Modules

- [ ] Add enterprise-shell `Rates` and `Documents` modules that work with the unified load workflow and remain customer-safe under Saber Launch review.
- [ ] Rates must support company-scoped read/write for linehaul, fuel, accessorials, cargo/equipment rate notes, carrier-facing rate confirmation values, and load-specific overrides without exposing margin, cost, or enterprise accounting internals.
- [ ] Documents must support Starter/Launch-created and enterprise-shell-created load documents, including selected legal document outputs, packet preview/export, and Documents Lite upload where enabled for created loads.
- [ ] Freight packets must include the subscribed company name and selected documents for BOL, carrier rate confirmation, POD, lumper receipt, scale ticket, hazmat certification when selected, and cross-border readiness when applicable.
- [ ] Required document and rate fields must block packet generation or STLoads push when missing, with fix actions routing to the correct shell panel and field.
- [ ] Update `apiroutes.md` with every rates, documents, upload, preview, packet, and export route touched.
- [ ] Add or update targeted tests for rate read/write, load-specific overrides, packet handoff, selected document rendering, company name display, PDF/export availability, upload gating, redaction of margin/cost, and tenant isolation.
- [ ] Run the targeted rates/documents/packet tests and record the pass/fail result before removing this batch.

### Batch 23 - Remaining Enterprise Modules Open In The Unified Shell

- [ ] Add or wire customer-facing shell panels for every enterprise route family not already completed by earlier batches: Dashboard, Command Center/Operations, Search, Search Quality, Load Boards, Tracking, LTL Orders, EDI/Tenders, Customers, Locations, Document Templates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, Fuel, Integrations, Compliance, Audit, Help, Messages, and Contact Log.
- [ ] Include all registered child/detail workflows for those modules: Load Board Detail, LTL Intake, LTL Detail, Customer Detail, Location Detail, Document Detail, Invoice Detail, Message Detail, and Contact Detail.
- [ ] During this phase, open these customer-facing modules for review instead of locking them, hiding them, or showing upgrade prompts.
- [ ] When a module depends on work that is not usable yet, show a professional customer-safe product panel with the available workflow, readiness state, or setup requirement without exposing internal routes, raw payloads, provider configuration, or billing internals.
- [ ] If an existing enterprise module is embedded, wrap it in a customer-safe boundary that enforces company scope, entitlement state, permissions, redacted errors, and no admin-only controls.
- [ ] Do not add plan-level feature locks in this batch; preserve only backend safety checks for authentication, company scope, route permission, admin-only controls, provider internals, raw integration data, and sensitive financial internals.
- [ ] Update `apiroutes.md` with every route touched for Dashboard, Operations, Search, Search Quality, Load Boards, Tracking, LTL Orders, EDI, Customers, Locations, Document Templates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, Fuel, Integrations, Compliance, Audit, Help, Messages, and Contact Log.
- [ ] Add or update targeted tests proving each module appears open in the shell, customer-safe panels render, no upgrade prompts appear during this phase, customer-facing module actions do not leak internals, and direct internal route access remains blocked.
- [ ] Run the targeted open-module tests and record the pass/fail result before removing this batch.

### Batch 24 - Unified Shell Backend Enforcement And API Hardening

- [ ] Ensure every customer-facing module route touched by `/tms` enforces authenticated session, company scope, route permission, CSRF on mutations, idempotency on write/retry routes, rate limits, stable redacted errors, and audit evidence.
- [ ] During this phase, do not enforce plan-level feature entitlement locks against customer-facing modules in `/tms`; keep the full TMS open for review while preserving auth, company, route-permission, CSRF, idempotency, rate-limit, stable-error, and audit controls.
- [ ] Ensure any future frontend gating remains presentation only and backend enforcement remains the source of truth once plan-level gating is added later.
- [ ] Ensure direct browser routes such as `/loads`, `/load-boards`, `/documents`, `/tasks`, `/dashboard`, admin, Feature Library, provider, raw webhook, and raw STLoads routes either require the correct internal permission or redirect/deny normal customer access safely.
- [ ] Ensure all failed provider calls, Places/mileage failures, packet failures, upload failures, STLoads failures, entitlement failures, and validation failures return customer-safe copy plus support-safe correlation details.
- [ ] Keep production support routing set to `development@sabertechlogistics.com`.
- [ ] Update `apiroutes.md` with the complete backend enforcement inventory for every route touched.
- [ ] Add or update targeted backend/frontend tests for auth, tenant isolation, permission denial, no plan-level module blocking during open review, CSRF, idempotency, rate limiting, audit evidence, stable errors, and direct-route blocking.
- [ ] Run the targeted backend enforcement tests and record the pass/fail result before removing this batch.

### Batch 25 - Unified Shell Professional Polish And Browser Smoke

- [ ] Apply a professional layout polish pass so the unified enterprise shell, left rail, module panels, forms, buttons, tables, wizard, and readiness panels have clear hierarchy, consistent spacing, and no awkward one-giant-scroll experience.
- [ ] Verify desktop, tablet, and mobile layouts for no overlapping text, no clipped labels, usable navigation, keyboard focus states, and visible primary actions.
- [ ] Ensure all buttons in customer-facing sections either complete a real action, navigate to a working customer-safe panel, or are visibly disabled with customer-safe explanatory copy.
- [ ] Preserve the full product surface in `/tms` for review while continuing to hide admin, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, and git push behavior.
- [ ] Update `apiroutes.md` with all final unified shell browser/API routes touched during the polish pass.
- [ ] Add or update targeted browser tests for desktop/mobile shell smoke, primary CTA behavior, left rail navigation, and every registered enterprise route family listed in Batch 18.
- [ ] Run the targeted browser smoke tests and record the pass/fail result before removing this batch.

### Batch 26 - Unified Saber TMS Production Acceptance Gate

- [ ] Verify `/tms` uses the enterprise Saber TMS shell and presents the complete customer-facing product surface open for review.
- [ ] Verify website subscription ownership is respected for future gating: Saber TMS exposes no Stripe internals or checkout implementation during this open-review phase.
- [ ] Verify the shell architecture can support later feature gating without currently locking, hiding, or upgrade-prompting customer-facing modules.
- [ ] Verify broker KYC, MC authority, FMCSA profile, BOC-3, and required broker validation gates block load creation, packet generation, or STLoads push when incomplete.
- [ ] Verify STLoads push remains fail-closed unless the configured target is exactly `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/`.
- [ ] Verify Google Places autocomplete and mileage estimation work from the load wizard and degrade cleanly with customer-safe copy when the provider returns quota, key, network, or validation errors.
- [ ] Verify freight packet generation includes the subscribed company name and selected legal documents for BOL, carrier rate confirmation, POD, lumper receipt, scale ticket, hazmat certification when selected, and cross-border readiness when applicable.
- [ ] Verify every registered enterprise route family listed in Batch 18 has a customer-safe shell panel or child action and matching route/API documentation.
- [ ] Verify normal customer sessions cannot access admin, Feature Library builder, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, or git push behavior.
- [ ] Update `apiroutes.md` with the final unified shell route inventory, including every browser/API route exercised by the acceptance gate.
- [ ] Run the final targeted unified shell frontend/backend tests and browser smoke tests, record the pass/fail result, and remove this batch only when every acceptance item is complete.
