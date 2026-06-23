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

These tasks replace the Starter-specific shell plan with one enterprise-grade Saber TMS shell. Saber Launch is a plan/entitlement level inside the same product, not a different or less mature product. Complete one batch at a time in file order. Remove each batch only after implementation is complete, `apiroutes.md` documents every browser/API route touched, targeted tests are updated and passing, and the verification result is recorded in the final handoff. For this work, the full customer-facing TMS product surface must be open in `/tms` for review; feature gating will be added in a later pass after the business decides what belongs in each plan. The `/tms` product inventory must be derived from the registered enterprise route surface in `frontend/src/app.rs`, not from a hand-written shortlist. Do not expose admin, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, or git push behavior to normal customers.

## UI/UX Operations Product Surface Direction

This section is UI/UX-only planning scope. It must not add backend behavior, database scope, API routes, permission changes, STLoads behavior, billing behavior, migration work, or production-readiness claims by itself. The goal is to turn the existing enterprise feature library into a usable Saber TMS product surface while preserving the current left navigation rail as the primary product map.

- Preserve the left navigation rail as the main product navigation. Do not replace it with route-owned navigation, module card stacks, or a second feature-library menu inside Operations.
- Add a professional collapse and expand control for the left navigation rail. The rail should slide left into a hidden or compact state, keep a visible restore affordance, preserve keyboard accessibility and focus order, avoid layout jump, and remember the operator preference when appropriate.
- Keep the rail interaction restrained and enterprise-grade: no playful drawer treatment, no oversized toggle, no decorative animation, and no loss of active-route context. The collapsed state should still feel like Saber TMS, not a mobile-only hamburger bolted onto a desktop app.
- Make `/operations` a Command Center cockpit instead of a visible feature library. Its primary job is to answer what needs attention now across loads, tasks, tracking, documents, EDI, billing, and load boards.
- Match the successful Load Boards information hierarchy: compact status overview, saved views or queue tabs, filter/search command row, dense work table, and contextual right inspector.
- Treat the left rail as module navigation and Operations queue tabs as work-state filters only. Recommended visible lanes are `My Work`, `Unassigned`, `Blocked`, `Late Risk`, and `Manager Review`; deeper module or exception filters should live in saved views, filter chips, or inspector context.
- Keep the main Operations surface table-first. The default table should prioritize `Priority`, `Work`, `Customer / Carrier`, `Owner`, `Due`, and `Next Action` so operators can scan and act without reading release evidence or engineering details.
- Move complexity into the right inspector. Assignment, escalation, snooze, request update, resolve, related records, activity, audit, and support details belong in the selected-record inspector instead of crowding the primary table and toolbar.
- Hide governance, support, route evidence, export internals, visual-regression evidence, and technical details behind explicit secondary surfaces such as `More`, `Support details`, admin-only panels, or collapsed technical-detail sections.
- Keep Operations visually consistent with the Load Boards dark enterprise language: near-black app background, raised blue-black work surfaces, strong low-glare borders, compact typography, restrained blue-silver active states, dense tables, sticky headers, and no decorative blobs or marketing-style cards.
- Keep top-level actions terse and operator-facing. The default header should feel like `Command Center` with actions such as `Refresh`, `Auto refresh`, `Saved View`, and `Export`; normal operators should not see raw route names, debug copy, readiness evidence, deployment language, or feature-library language.
- Preserve the shared top command search and New Load workflow. Operations should not duplicate global command search, left-rail navigation, or the app-level New Load affordance unless the route has a context-specific primary action.
- Maintain responsive usability. Desktop should keep the rail, table, and inspector working together; laptop widths should wrap toolbars cleanly; narrow widths may stack or sheet the inspector; the collapsible rail must not cause horizontal page scroll or overlap work surfaces.
- Keep accessibility non-negotiable: visible focus states, accessible names for icon controls, keyboard-operable rail collapse/expand, preserved skip-to-content behavior, readable contrast, no overlapping text, and no hidden controls required for core work.

### UI/UX North Star

Every enterprise page should feel like the approved Load Boards surface: dark, dense, operational, table-first where the workflow is record-heavy, restrained in motion and color, and organized so complexity moves into the inspector or explicit secondary panels instead of crowding the first screen.

### Left Rail Collapse Behavior

- Define three rail states before implementation: expanded desktop rail, compact rail, and hidden rail. Expanded remains the default until the operator changes it.
- Expanded rail keeps company identity, group headings, module codes, labels, badges, active route, and scroll behavior visible.
- Compact rail may keep only the brand mark, module codes, badges, active route marker, and tooltips or accessible names for labels.
- Hidden rail slides left out of the work area and leaves a professional restore control fixed near the left edge of the application shell.
- The collapse/expand affordance should be a small icon button with a clear accessible name, visible focus ring, and restrained hover/active states. It should not look like a marketing drawer, mobile-only hamburger, or oversized call-to-action.
- The active route must remain discoverable in compact and hidden states through the restore control, browser route, page header, or compact active marker.
- Rail state should avoid abrupt content jumps. The work surface may smoothly reclaim horizontal space, but table, inspector, top command, and skip-to-main behavior must remain stable.
- Persist the operator rail preference when a safe frontend storage pattern already exists; if not, default to expanded on first load and avoid adding backend preference scope in this UI/UX pass.
- Desktop and laptop may support expanded, compact, and hidden states. Narrow and mobile-adjacent layouts may use hidden or temporary overlay behavior, but must keep focus trapping, escape behavior, and restore behavior professional.

### Route Surface Hierarchy

- Operations: Command Center cockpit. Table-first with queue lanes, compact metrics, filters, contextual inspector, and support details hidden behind explicit controls.
- Load Boards: Preserve the approved structure as the pattern reference. Do not regress its board scanning, filters, metrics, table, and inspector hierarchy.
- Loads: Record/workflow-first. Use list/detail or table/inspector patterns for existing loads, and a focused guided flow for New Load. Do not turn load creation into a dashboard.
- Tasks: Queue-first. Prioritize assignment, SLA, owner, status, source record, next action, and bulk selection only after rows are selected.
- Tracking: Exception and status-first. Prioritize late risk, stale updates, carrier contact, appointment impact, and load context with detail in the inspector.
- Documents and Document Templates: Worklist-first for operational documents, template-library-first only inside the template route, with previews on paper surfaces rather than dark cards.
- Customers, Shippers, Carriers, Assets, and Locations: Master-data table-first with saved views, filters, health/risk signals, and right inspectors for relationships, restrictions, notes, and actions.
- Finance/Admin routes: Quiet operational workspaces, not marketing pages. Use route-backed tables, compact summaries, clear permission states, and explicit support/admin detail sections.
- Help, Messages, and Contact Log: Communication-first surfaces with compact lists, conversation/detail panes, and no feature-library card grids.

### UI/UX Implementable Task Backlog

Each task below is UI/UX-only implementation scope. A task is complete only when the affected route keeps existing backend contracts, preserves tenant and permission boundaries, avoids fake data, passes targeted route tests, and passes desktop/laptop/narrow no-overlap checks.

#### Load Boards Operations Console Tasks


#### Tracking Exceptions Console Tasks


#### Search Command Center Tasks


#### LTL Order Desk Tasks

- [ ] **UX-045:** Hide bulk actions (`Assign Owner`, `Request Tracking`, `Export`, `Print Labels/BOL`, `Update Status`, `Archive`) until at least one row is selected.
- [ ] **UX-046:** Replace the large `0 selected` panel with quiet selected-count context and a compact bulk bar after selection.
- [ ] **UX-047:** Move table utility actions (`Columns`, `Saved View`, `Export`, `More`) into the table region or toolbar.
- [ ] **UX-048:** Configure the LTL order table around `Order`, `Status`, `Customer`, `Shipper`, `Consignee`, `Pickup`, `Delivery`, `Exception`, and `Next Action`.
- [ ] **UX-049:** Replace the empty list inspector with current view, record count, exception count, and copy to create an order or select a row for shipment details, documents, tracking, claims, and billing readiness.
- [ ] **UX-050:** Update selected-row inspector content to prioritize shipment details, documents, tracking, claims, billing readiness, owner, status history, and safe next actions.
- [ ] **UX-051:** Rework `New LTL Order` into a guided intake form with sections `Parties`, `Pickup`, `Delivery`, `Freight`, `Billing`, `Accessorials`, and `References`.
- [ ] **UX-052:** Add section readiness (`Ready`, `Needs 2`, `Optional`) and ensure global readiness matches visible field/section issues.
- [ ] **UX-053:** Apply field widths by expected content: short for pickup date, delivery date, pieces, weight, class; medium for billing terms and references; wide for customer, shipper, consignee, commodity; full width for instructions and accessorial notes.
- [ ] **UX-054:** Add helper text for customer, pickup window, freight class, and billing terms.
- [ ] **UX-055:** Move `Validate`, `Create Order`, readiness copy, draft state, validation result, and submit disabled reason into a professional submit/status bar.
- [ ] **UX-056:** Rename the floating `Orders` action to a clear secondary `Back to Orders` action.
- [ ] **UX-057:** Make `Accessorials` a contained checklist, chip group, or toggle section with visible selected count and operator-safe unavailable reasons.
- [ ] **UX-058:** Preserve entered data on validation failures and keep the active section stable while showing field-level issues.

#### EDI Tender Desk Tasks

- [ ] **UX-059:** Rework EDI / Tenders into a deadline-driven tender queue with route header, status strip, queue tabs, compact filters, table, and inspector.
- [ ] **UX-060:** Keep primary queue tabs `Incoming`, `Pending Review`, `Accepted`, `Rejected`, and `Response Issues`.
- [ ] **UX-061:** Move the tender table up so first useful rows are not buried behind filters, saved views, bulk actions, pagination, or table settings.
- [ ] **UX-062:** Add status indicators `New`, `Pending Review`, `Needs Pricing`, `Needs Capacity`, `Expiring Soon`, and `Failed Response`.
- [ ] **UX-063:** Treat the secondary chip row as active filters or saved views only, not competing navigation.
- [ ] **UX-064:** Collapse advanced filters and keep first-row filters to search, status, customer, partner, deadline, lane, and `More filters`.
- [ ] **UX-065:** Move owner, pickup, delivery, equipment, commodity, pricing, capacity, duplicate, exception, updated, and mode into advanced filters, active chips, or saved views.
- [ ] **UX-066:** Move `Compact`, `Comfort`, `Columns`, `Standard`, and `Wide` into `View` or `Table settings`.
- [ ] **UX-067:** Hide `Task` and `Bulk` until rows are selected; after selection show `1 selected`, `Assign task`, `Accept`, `Reject`, `Request pricing`, and `More`.
- [ ] **UX-068:** Fix EDI horizontal overflow so filters, saved views, chips, and settings wrap/scroll within their containers and table horizontal scroll stays inside the table region.
- [ ] **UX-069:** Replace `Cursor 0` pagination copy with `Rows per page: 50`, `Page 1`, `Previous`, and `Next`.
- [ ] **UX-070:** Add empty selection copy `No tender selected` with guidance to review customer, lane, deadline, pricing, capacity, EDI response status, and available actions.
- [ ] **UX-071:** Configure the tender table around `Tender`, `Customer`, `Partner`, `Status`, `Deadline`, `Time Left`, `Origin`, `Destination`, `Equipment`, `Rate`, and `Next Action`.
- [ ] **UX-072:** Keep `Import` visually secondary unless manual EDI import is the route's primary workflow.
- [ ] **UX-073:** Update selected-row inspector content to prioritize customer, partner, lane, deadline, time left, pricing, capacity, duplicate risk, response status, audit/activity, and safe accept/reject/request actions.

#### Documents Workspace Tasks

- [ ] **UX-074:** Make Documents and Document Templates feel like one Documents Workspace family while preserving their separate jobs.
- [ ] **UX-075:** Rework Documents as an operational worklist so first useful document rows appear earlier and filters/upload controls support the table.
- [ ] **UX-076:** Rework Document Templates as a template library/editor where active, blocked, review-needed, and generation-ready states are visible early.
- [ ] **UX-077:** Compact Documents tabs to `Library`, `Review`, `Checklist`, and `Sources`.
- [ ] **UX-078:** Compress Documents filters to search, document type, review status, source, and `More filters`.
- [ ] **UX-079:** Move owner, customer, carrier, date, record type, record ID, file name, file hash, external source ID, RFC3339 received time, size bytes, and upload status into advanced filters or support details.
- [ ] **UX-080:** Separate upload from search using a focused drawer, modal, or compact upload panel with upload document, attach target, document type, file, and upload action.
- [ ] **UX-081:** Configure Documents table columns as `Document`, `Type`, `Related Record`, `Customer / Carrier`, `Status`, `Source`, `Uploaded`, and `Next Action`.
- [ ] **UX-082:** Add Documents empty state `No documents yet` with supporting copy for PODs, rate confirmations, BOLs, invoices, and supporting files.
- [ ] **UX-083:** Add safe Documents empty actions such as `Upload` or `Clear filters` when route-backed and applicable.
- [ ] **UX-084:** Replace the empty Documents inspector with `No document selected` and guidance for preview, review status, related record, source, versions, audit, and actions.
- [ ] **UX-085:** Compact Document Templates primary tabs to `Templates`, `Rate Confirmations`, `Invoices`, `BOL`, and `Email`.
- [ ] **UX-086:** Move template parts (`Body`, `Header`, `Footer`, `Logo`, `Signatures`, `Page`, `Terms`, metadata, editor sections) into selected-template inspector, editor drawer, or preview/editor mode.
- [ ] **UX-087:** Compress Document Templates filters to search templates, type, status, owner, customer, and `More filters`.
- [ ] **UX-088:** Convert the validation dashboard into a compact status strip with `Templates`, `Publish Blockers`, `Generation Blockers`, and `Approvals`.
- [ ] **UX-089:** Hide template bulk actions (`0 selected`, archive, owner, reason, run) until rows are selected.
- [ ] **UX-090:** Replace browser-default checkbox blocks with dark-theme table checkboxes and visible focus states.
- [ ] **UX-091:** Configure Document Templates table columns as `Template`, `Category`, `Status`, `Version`, `Owner`, `Usage`, `Updated`, and `Next Action`.
- [ ] **UX-092:** Replace the empty template inspector with `Select a template` and guidance for versions, dependencies, assignments, usage, approvals, audit, preview, and exports.
- [ ] **UX-093:** Show preview, PDF, DOCX, export, body/header/footer/terms fields, and generation controls only after template selection or inside focused editor/preview workflows.
- [ ] **UX-094:** Remove page-wide horizontal scroll; keep horizontal scroll inside document/template table regions only.
- [ ] **UX-095:** Preserve paper styling for previews, generated PDFs, DOCX exports, downloads, and customer-facing output.

#### New Load Guided Build Tasks


#### Rates Production Freeze Tasks

These Rates tasks are full production-freeze scope for the enterprise Saber TMS pricing workspace. Implement them in the grouped batches below to reduce build time while preserving the current Load Boards/Operations UI language: compact command header, status strip, saved-view tabs, dense filters, route-backed table, right inspector, restrained dark theme, no fake rows, and no raw technical copy. Cost, margin, carrier buy rates, approval evidence, imports, exports, and audit details must remain permission-gated and tenant-scoped.

- [ ] **Rates Task 1 - Batch A, route shell and table foundation:** Build the Rates route as a table-first finance workspace with header `Finance / Rates`, primary action `New Rate`, compact actions `Refresh`, `Columns`, `Export`, and primary tabs `Active`, `Pending Approval`, `Expired`, `Drafts`, `Import Review`, and `Saved Views`. Frontend and backend work may be completed together if the route already has a safe API surface; otherwise render unavailable controls with operator-safe reasons instead of mocked behavior.
- [ ] **Rates Task 2 - Batch A, route-backed list contract:** Back the Rates table with company-scoped rate records only, stable pagination, sorting, filtering, loading, empty, no-results, denied, degraded, and request-failed states. The table must not render demo rows, guessed rates, cross-company records, raw ids as primary labels, raw enum labels, API routes, SQL, stack traces, provider payloads, or placeholder business data.
- [ ] **Rates Task 3 - Batch A, default table columns:** Configure default columns as `Customer`, `Carrier`, `Lane`, `Mode`, `Equipment`, `Service Level`, `Rate Type`, `Sell`, `Cost`, `Margin`, `Effective`, `Expires`, `Approval`, `Source`, and `Next Action`. Cost and margin columns must hide, redact, or show intentional restricted states for users without rate-field permission; the UI must never leak restricted financial values through tooltips, exports, inspector summaries, or search payload display.
- [ ] **Rates Task 4 - Batch A, filters and saved views:** Add compact first-row filters for search, customer, carrier, lane, mode, equipment, effective status, approval state, and `More filters`. Move source, owner, commodity, hazmat, temperature, service level, rate type, created date, updated date, expiration window, margin risk, and import batch into advanced filters, active chips, or saved views. Filter chips must use freight language and preserve saved-view context.
- [ ] **Rates Task 5 - Batch A, right inspector baseline:** Replace the empty inspector with `No rate selected` and guidance to select a rate for customer, carrier, lane, equipment, pricing, effective window, approval state, version, usage, and activity. For selected rows, show inspector sections `Summary`, `Customer`, `Carrier`, `Lane`, `Equipment`, `Pricing`, `Accessorials`, `Effective Window`, `Approval`, `Usage`, `Activity`, and `Documents`, with restricted values redacted consistently.
- [ ] **Rates Task 6 - Batch B, rate data model and validation:** Define and persist the production rate fields needed by the UI: customer, carrier, origin zone/city/state/postal range, destination zone/city/state/postal range, lane direction, mode, equipment, temperature requirements, hazmat flag, commodity restrictions, service level, rate type, sell rate, buy/cost rate, currency, minimum charge, fuel surcharge rule, accessorial schedule, effective date, expiration date, approval state, version, owner, source, notes, and audit metadata. Validation must reject missing parties, invalid lanes, invalid date windows, unsupported equipment/mode combinations, negative rates where not explicitly permitted, and unsafe cross-company references.
- [ ] **Rates Task 7 - Batch B, New Rate workflow:** Build `New Rate` as a focused drawer, modal, or route-backed form using sections `Parties`, `Lane`, `Equipment`, `Pricing`, `Accessorials`, `Effective Window`, and `Approval`. The form must use shared form field formatting, visible labels, currency/date formatting, field-level validation, section readiness, disabled submit reasons, pending/saved/failed feedback, idempotent submit behavior, and preservation of entered values after validation failure.
- [ ] **Rates Task 8 - Batch B, edit, clone, expire, and safe mutations:** Add permissioned inspector actions for `Edit`, `Clone`, `Submit Approval`, `Approve`, `Reject`, `Expire`, `Create Quote`, `View Loads`, and `Export Evidence` only when the current rate state and user permissions allow them. Dangerous or irreversible actions must use confirmation or approval flows that name the rate, affected lane, active load usage, and consequence before mutation.
- [ ] **Rates Task 9 - Batch C, versioning and audit:** Every rate create, edit, clone, approval, rejection, expiration, reactivation, import, export, and load-link decision must create sanitized audit evidence and preserve version history. The inspector must show the active version, previous version, changed fields, actor, timestamp, approval evidence, source, correlation id where safe, and rollback or replacement context when available without exposing restricted payloads.
- [ ] **Rates Task 10 - Batch C, approval workflow:** Implement approval states and transitions for new rates, changed rates, expired-rate reactivation, imported rates with warnings, carrier buy rates above threshold, below-policy margins, and manual overrides. Pending approval rows must surface approver, reason, submitted by, submitted time, blocking issues, and safe actions; approval cannot be bypassed from the UI.
- [ ] **Rates Task 11 - Batch C, margin protection:** Add margin policy checks for missing carrier cost, below-minimum margin, negative margin, expired sell rate, expired buy rate, accessorial mismatch, and customer-specific margin exception requirements. Normal operators must see operator-safe risk labels such as `Needs pricing review`, `Below policy`, or `Cost missing`; only permissioned users may see exact cost, margin, or threshold values.
- [ ] **Rates Task 12 - Batch D, accessorial and fuel schedules:** Support linked accessorial and fuel surcharge schedules for detention, layover, TONU, lumper, stop-off, driver assist, fuel surcharge, chassis, storage, reefer fuel, hazmat, residential, limited access, and customer/carrier-specific charges where applicable. The UI must show selected count, unavailable reasons, effective windows, included/excluded state, and audit history without turning accessorials into page-wide card stacks.
- [ ] **Rates Task 13 - Batch D, rate matching and lookup:** Add rate lookup behavior for customer, carrier, origin, destination, lane, equipment, mode, service level, and effective date so New Load, EDI pricing review, Load Boards, and carrier assignment workflows can find the correct active rate or return a clear `No active rate found` state. Matching must respect tenant scope, effective windows, approval state, restricted financial fields, and rate precedence rules.
- [ ] **Rates Task 14 - Batch E, import review:** Build Import Review as a controlled rate-sheet workflow with validate-before-apply behavior, accepted/rejected/warning counts, duplicate detection, effective-date conflicts, missing customer/carrier/lane references, invalid equipment/mode/service level, margin warnings, preview rows, apply token, idempotent execution, and sanitized import audit evidence. Bad rows must never apply silently.
- [ ] **Rates Task 15 - Batch E, export controls:** Export must be secondary, permissioned, company-scoped, row-count capped, filter-aware, and audited. Restricted fields such as cost, margin, buy rate, approval evidence, and internal notes must be omitted or redacted when the operator lacks permission. Exported files should use clean paper/business styling where applicable and no dark application chrome.
- [ ] **Rates Task 16 - Batch F, expiration and renewal operations:** Surface `Expiring Soon`, `Expired`, `Renewal Needed`, `Replacement Active`, and `Used on Active Loads` signals in the table and inspector. Expiring or replacing a rate must show active load usage, linked customer/carrier agreements, replacement rate if one exists, and blocked/unavailable reasons before the operator can complete the action.
- [ ] **Rates Task 17 - Batch F, usage visibility:** Show rate usage in the inspector with active loads, historical loads, last used date, linked customer contract, linked carrier agreement, quote/loadboard references, and permissioned revenue/cost/margin summaries. Usage links must route operators to existing Loads, Customers, Carriers, Load Boards, or Documents surfaces without exposing raw route internals.
- [ ] **Rates Task 18 - Batch G, permissions and redaction matrix:** Define and enforce frontend and backend permission gates for viewing sell rates, viewing carrier cost, viewing margin, creating rates, editing rates, approving rates, importing rates, exporting rates, expiring/reactivating rates, overriding margin policy, and viewing audit details. Denied actions must look intentional, explain the operator-safe reason, and match API denial behavior.
- [ ] **Rates Task 19 - Batch G, concurrency and data integrity:** Protect rate edits, approvals, imports, and expirations with CSRF, idempotency, stale-version detection, stable validation errors, and multi-user conflict behavior. If another user changes a rate while it is open, preserve the current inspector/form context and show a safe refresh or conflict resolution path rather than overwriting silently.
- [ ] **Rates Task 20 - Batch H, responsive and accessibility pass:** Verify the Rates route at 1440, 1280, 900, and 640 widths. The left rail, top command, tabs, filter bar, table, inspector, drawers, import review, and New Rate form must have no overlapping text, no page-wide horizontal scroll, visible focus states, keyboard-operable controls, accessible names, responsive inspector sheet behavior, and readable dark-theme contrast.
- [ ] **Rates Task 21 - Batch H, observability and support details:** Add admin/support-only diagnostics for safe rate route health, import batch status, export status, audit availability, degraded dependencies, and last refreshed state. Support details must stay collapsed by default and must not expose raw provider payloads, credentials, tokens, SQL, stack traces, unrestricted financial internals, or debug-only route names to normal operators.
- [ ] **Rates Task 22 - Batch I, route docs, tests, smoke, and freeze gate:** Document every Rates browser/API route touched in `apiroutes.md`, add targeted frontend/backend tests for list, detail, create, edit, clone, approval, margin restriction, import, export, permissions, audit, empty/error states, and responsive no-overlap behavior, then create Rates production signoff evidence. Rates is not frozen until tests pass, route docs are current, no fake data remains, restricted fields are proven redacted, and finance, operations, security, QA, and engineering owners sign off.
- [ ] **Rates Task 23 - Batch J, rate basis and calculation rules:** Add explicit rate basis support for `Flat`, `Per Mile`, `Per Hundredweight`, `Per Pallet`, `Per Shipment`, `Per Stop`, `Zone`, `Tariff`, and `Manual Quote` where applicable. Frontend fields and backend validation must capture mileage source, distance basis, unit system, currency, rounding rule, minimum charge, maximum charge, and calculation preview without exposing raw formulas or restricted cost logic to unpermissioned users.
- [ ] **Rates Task 24 - Batch J, tiered pricing and thresholds:** Support tiered mileage, weight breaks, volume breaks, pallet breaks, multi-stop increments, minimum margin floor, and customer/carrier-specific threshold rules. The New Rate form and inspector must show tiers in a compact table or contained editor with validation for gaps, overlaps, negative tiers, impossible ranges, unsupported units, and effective-window conflicts.
- [ ] **Rates Task 25 - Batch K, precedence and overlap rules:** Define and enforce rate precedence when multiple approved active rates match the same shipment, using an explicit order such as customer contract, customer lane rate, carrier agreement, tariff, spot quote, benchmark, and manual fallback. The UI must show which rate won, why it won, which matching rates were skipped, and whether the operator has permission to view skipped financial details.
- [ ] **Rates Task 26 - Batch K, conflict detection:** Detect overlapping active or pending rates for the same customer, carrier, lane, mode, equipment, service level, accessorial schedule, and effective window. Conflicts must block unsafe activation or require an approved override with reason, approver, replacement relationship, and audit evidence; the table and inspector should show operator-safe labels such as `Overlapping rate`, `Replacement needed`, or `Precedence override`.
- [ ] **Rates Task 27 - Batch L, contract and document evidence:** Link rates to customer contracts, carrier agreements, rate sheets, emails, PDFs, approval documents, and supporting files in Documents. The inspector must show document type, status, version, effective window, restricted access state, and safe navigation to the existing Documents surface; rate creation and approval must not require fake attachments when no route-backed document exists.
- [ ] **Rates Task 28 - Batch L, quote-to-rate promotion:** Allow approved spot quotes or pricing-review outcomes to be promoted into reusable rates with source tracking, expiration, customer/carrier/lane inheritance, approval requirements, and version history. Promotion must preserve the original quote record, show what fields will become reusable, and prevent silent conversion of one-off quotes into contract rates.
- [ ] **Rates Task 29 - Batch M, sell/buy separation:** Make customer billing rates, carrier pay rates, billing accessorials, carrier accessorials, fuel rules, and margin outputs explicit and separately permissioned. The UI must avoid implying that customer sell terms and carrier buy terms are the same agreement, and backend contracts must preserve separate calculation paths, audit events, and redaction behavior.
- [ ] **Rates Task 30 - Batch M, historical lock on rated loads:** When a rate is used on a load, quote, tender, loadboard posting, invoice, or carrier settlement, store the rate version and calculated amounts used at rating time. Later rate edits, expirations, imports, or replacements must not silently change historical load economics; the inspector should show `Used version` and link to recalculation only when a controlled workflow exists.
- [ ] **Rates Task 31 - Batch N, recalculation workflow:** Add a controlled recalculation workflow for affected loads, quotes, tenders, postings, invoices, and settlements when a rate changes or is replaced. Recalculation must preview selected, eligible, skipped, blocked, permission-restricted, and already-closed records before mutation, require confirmation or approval where financial impact exceeds policy, and audit before/after amounts without exposing restricted financial fields.
- [ ] **Rates Task 32 - Batch N, billing and closeout protection:** Block unsafe rate changes from altering closed, invoiced, paid, disputed, legal-hold, or accounting-exported records unless an approved adjustment workflow exists. Operators must see clear states such as `Closed load locked`, `Invoice adjustment required`, `Settlement already exported`, or `Legal hold active` rather than raw accounting or permission errors.
- [ ] **Rates Task 33 - Batch O, currency, tax, and locale policy:** Define whether v1 is USD-only or multi-currency. If multi-currency is enabled, add currency code, exchange-rate source, exchange-rate timestamp, tax/fee treatment, unit system, rounding, and display locale rules with permissioned audit evidence. If v1 is USD-only, the UI and backend must reject non-USD rates with operator-safe validation copy instead of accepting ambiguous values.
- [ ] **Rates Task 34 - Batch O, benchmark and market comparison:** Add optional benchmark or market-rate comparison as reference-only context when a safe source exists. Benchmark values must be labeled as reference, source-stamped, permission-gated, excluded from authoritative rating unless explicitly promoted through approval, and hidden during provider degradation rather than replaced with guessed values.
- [ ] **Rates Task 35 - Batch P, migration and fixture policy:** Define rate migration, seed data, and sanitized fixture policy for existing customer contracts, carrier agreements, rate sheets, spot quotes, and historical load-rated amounts. Migration evidence must prove tenant isolation, no real customer data in test fixtures, checksum or rollback coverage where applicable, import dry-run results, redaction checks, and route documentation updates before production freeze.
- [ ] **Rates Task 36 - Batch P, final pricing acceptance matrix:** Extend the Rates freeze gate with scenario tests for overlapping rates, precedence selection, tiered pricing, rate-basis calculation, quote promotion, contract evidence, historical lock, recalculation preview, closed-load protection, currency rejection or conversion, benchmark degradation, permission redaction, import/export controls, and audit evidence. Rates cannot freeze until these scenarios pass in frontend, backend, and browser smoke coverage.

##### Rates Final Hardening Tasks

These tasks close the remaining enterprise rating gaps after the core Rates production-freeze work. Keep them batched so rating logic, UI explainability, exception routing, and integration contracts can be completed together without creating a second pricing product.

- [ ] **Rates Hardening Task 1 - Batch Q, lane normalization and match confidence:** Define normalized lane matching for facility, exact postal, postal prefix, city/state, market, zone, region, radius, state, country, and cross-border lanes. Frontend and backend must show match confidence, matched geography level, skipped geography levels, alias resolution, and operator-safe `Why did this rate match?` copy without exposing raw query internals.
- [ ] **Rates Hardening Task 2 - Batch Q, duplicate and near-duplicate detection:** Detect exact duplicates and near duplicates caused by customer aliases, carrier aliases, facility aliases, postal formatting, lane direction, equipment aliases, mode aliases, service-level aliases, date overlap, and slight rate differences. The UI must show `Possible duplicate`, comparison details, merge/ignore/replace actions where permissioned, and audit evidence for the decision.
- [ ] **Rates Hardening Task 3 - Batch R, rating explainability:** Add a rating explanation model that records and displays the selected rate, version, precedence reason, lane match, rate basis, miles or units, tiers, minimums, maximums, fuel, accessorials, overrides, skipped alternatives, restricted values, and final amount. Explainability must be available from the Rates inspector and from any load, tender, quote, posting, invoice, or settlement that used the rate.
- [ ] **Rates Hardening Task 4 - Batch R, test rating simulator:** Add a permissioned `Test Rate` workflow where pricing users can enter customer, carrier, origin, destination, equipment, mode, service level, date, weight, miles, pieces, pallets, dimensions, and accessorials to preview the matched rate and calculation explanation. Simulator runs must not create loads, quotes, invoices, settlements, audit-sensitive mutations, or fake production rows.
- [ ] **Rates Hardening Task 5 - Batch S, tariff and LTL rating governance:** If LTL or tariff-based rating is supported, add tariff authority, tariff version, rule item, freight class, NMFC, density, dimensions, stackable flag, oversize flag, deficit-rating rule, publication date, and reclass-risk indicators. If unsupported in v1, the UI and backend must show intentional `Tariff rating not configured` states instead of accepting ambiguous tariff fields.
- [ ] **Rates Hardening Task 6 - Batch S, customer and carrier rating rule profiles:** Support customer-specific billing rules and carrier-specific pay rules that affect rating, including minimum miles, mile rounding, fuel inclusion/exclusion, accessorial caps, detention start rules, quick-pay deduction, factoring constraints, required quote id, required contract reference, and customer/carrier-specific override approval. Rules must be visible in the inspector, permissioned, versioned, and included in rating explainability.
- [ ] **Rates Hardening Task 7 - Batch T, exception queue integration:** Create pricing-review or task queue items for no active rate found, below-policy margin, rate conflict, possible duplicate, rate expiring, approval overdue, import warning, recalculation blocked, tariff not configured, and benchmark/provider degraded states. Exception rows must link back to the originating rate/load/tender/quote, preserve tenant scope, avoid duplicate active tasks, and show safe next actions.
- [ ] **Rates Hardening Task 8 - Batch T, approval SLA and escalation:** Add SLA aging for pending rate approvals with submitted time, due time, approver, backup approver, escalation owner, overdue state, reminder state, and blocked reason. The UI must surface approval age in tabs, table, and inspector; backend logic must prevent stale approvals from silently activating rates after policy windows expire.
- [ ] **Rates Hardening Task 9 - Batch U, API and integration contracts:** Define stable API contracts for rate lookup, rate explanation, quote creation from rate, rate import validation, import execution, export, recalculation preview, recalculation execution, and rate usage lookup. Contracts must include version metadata, idempotency requirements, permission/redaction behavior, stable errors, tenant isolation tests, and route documentation in `apiroutes.md`.
- [ ] **Rates Hardening Task 10 - Batch U, dispute and adjustment support:** Link rate version evidence, calculation explanation, contract evidence, approval history, and recalculation history to customer invoice disputes, carrier pay disputes, claims, credits, rebills, and adjustment workflows. Dispute users must see enough evidence to resolve the issue while restricted cost, margin, settlement, and internal notes remain redacted by permission.
- [ ] **Rates Hardening Task 11 - Batch V, final hardening smoke and release blockers:** Add browser, frontend, backend, and integration tests for lane normalization, near-duplicate detection, rating explainability, test rating, tariff/LTL states, customer/carrier rating rules, exception routing, approval SLA escalation, API contract redaction, and dispute evidence. Any failure in these scenarios is a Rates release blocker until fixed or explicitly descoped with owner signoff.

##### Rates Governance And Operations Tasks

These tasks are the final Rates governance layer for production freeze. They should be implemented after the core and hardening batches, or alongside them when the same backend/frontend surfaces are already being touched.

- [ ] **Rates Governance Task 1 - Batch W, segregation of duties:** Enforce segregation of duties for sensitive rate workflows so the same operator cannot both create or materially edit and approve the same rate when margin, cost, contract, import, override, expiration, or recalculation thresholds require review. Frontend controls must show intentional blocked states, and backend approval routes must reject self-approval with stable operator-safe errors and audit evidence.
- [ ] **Rates Governance Task 2 - Batch W, bulk rate actions:** Add permissioned bulk actions for submit approval, assign owner, expire, replace, export review, import correction, and archive/retention review where supported. Bulk review must summarize selected, eligible, skipped, blocked, restricted, high-risk, active-load-linked, and approval-required records before mutation, then preserve filters, selection context, and audit evidence.
- [ ] **Rates Governance Task 3 - Batch X, performance budgets:** Define measurable performance targets for rate list load, search, filters, sort, pagination, inspector selection, New Rate validation, import validation, export generation, rate lookup, matching, explanation, and recalculation preview. Add frontend/backend checks or documented smoke evidence so large rate books remain usable without request storms, table jank, route timeouts, or provider-style raw errors.
- [ ] **Rates Governance Task 4 - Batch X, retention and legal hold:** Define retention rules for rate records, versions, approvals, imports, exports, calculation explanations, quote promotions, recalculation evidence, dispute evidence, and audit events. Legal hold must block purge, destructive archive, evidence deletion, and unsafe redaction while preserving normal read permissions and showing `Legal hold active` in the inspector and support details.
- [ ] **Rates Governance Task 5 - Batch Y, external visibility rules:** Define whether customers, carriers, customer portals, carrier portals, APIs, emails, generated documents, and exports may see sell rates, buy rates, quotes, accessorial schedules, fuel rules, benchmark context, approval evidence, and calculation explanations. External-facing surfaces must use safe business labels, redact restricted values, and avoid exposing internal margin, carrier cost, skipped alternatives, or approval internals.
- [ ] **Rates Governance Task 6 - Batch Y, data quality dashboard:** Add a compact admin/support data quality view or saved view set for missing lanes, expired agreements, rates without documents, rates without approval, rates missing cost, invalid effective windows, possible duplicates, overlapping active rates, stale approvals, import warnings, missing accessorial schedules, and failed matching. Each issue must link to the affected rate or workflow and show owner, severity, age, and safe next action.
- [ ] **Rates Governance Task 7 - Batch Z, operational runbook:** Create a Rates operational runbook for rate matching failure, wrong rate used on active load, wrong rate discovered after closeout, import failure, export failure, margin rule failure, approval SLA breach, duplicate/conflict cleanup, recalculation rollback, benchmark/provider degradation, and legal hold or retention questions. The runbook must include owner, severity, customer-impact language, diagnosis steps, rollback/adjustment path, smoke checks, and escalation contacts.
- [ ] **Rates Governance Task 8 - Batch Z, governance freeze acceptance:** Extend the final Rates release gate with tests and evidence for segregation of duties, bulk review counts, performance budgets, retention/legal hold, external visibility redaction, data quality queues, and runbook coverage. Rates cannot be marked production-frozen until governance blockers have owner signoff or an explicit descoping decision recorded in release evidence.

### Shared UI Pattern Contract

Use shared or visually consistent route patterns so pages stop feeling hand-built from unrelated feature cards:

- `CommandHeader`: route title, short eyebrow, one primary action, and compact secondary actions.
- `StatusStrip`: compact metrics or health indicators with equal-height cells and no oversized dashboard cards.
- `SavedViewTabs`: route-owned work-state tabs or saved views; horizontally scrollable or wrapped without overlap.
- `FilterBar`: dense filters, search, clear controls, and filter chips.
- `WorkTable`: sticky header, constrained columns, row hover, selected row state, horizontal scroll inside the table region, and no fake placeholder rows.
- `RightInspector`: selected-record details, safe actions, related records, activity, audit, and support details.
- `EmptyState`: concise loading, no-records, no-results, degraded, denied, and request-failed states with no invented business data.
- `SupportDetails`: collapsed technical or governance details for admin/support users only when useful.
- `RailToggle`: shared collapse/expand affordance for the product rail with keyboard, focus, and responsive behavior.
- `FormField`: consistent label, control, hint, validation, disabled, required, and focus treatment for enterprise forms.
- `FormSection`: compact grouped fields with clear section status, stable grid tracks, and no oversized empty space.
- `DensityControl`: route-level compact/standard density where the workflow needs repeated operator scanning.
- `ModalDialog`: confirmations, bulk reviews, destructive actions, and focused secondary work with consistent focus and escape behavior.
- `DrawerSheet`: mobile or narrow-width inspector/support surfaces that preserve context without breaking the main route.
- `ActionFeedback`: shared clicked, pending, saved, failed, retry, blocked, and validation feedback placement.
- `SubmitBar`: form-level readiness, save draft, submit, disabled reason, and remaining-required-field status.

### Form Field Formatting Contract

Enterprise forms, especially New Load, must be reformatted so they feel like usable operating surfaces instead of sparse debug forms.

- Use a stable form grid with predictable column tracks. Desktop forms may use two or three columns when fields are short, but long text fields, notes, addresses, and instructions should span the right width instead of being squeezed.
- Align labels consistently above controls. Do not mix floating labels, left labels, placeholder-only labels, and unlabeled controls in the same form.
- Every input, select, textarea, checkbox, date field, autocomplete, and toggle must have a visible label and an accessible name.
- Place short helper text directly below the relevant control. Helper text should explain required format, missing setup, disabled reason, or next safe action without exposing raw route names or internal state.
- Required fields should use a restrained required marker or section status, not loud red decoration before validation.
- Validation should appear inline at the field and summarized at the section or submit area. Do not make operators hunt through the left step list to find what failed.
- Disabled fields must remain readable and explain why they are disabled, unavailable, or not configured.
- Selects with no configured options should render as a clear disabled state with setup-safe copy, not as an ordinary empty dropdown.
- Checkbox and toggle controls should use product-standard styling, not browser-default gray boxes that look unfinished on the dark theme.
- Field widths should match expected content. Short codes, IDs, dates, weights, equipment counts, and postal codes should not stretch across the whole form; addresses, names, references, notes, and instructions can span wider tracks.
- Use consistent vertical rhythm: label, control, helper/error copy, then next row. Avoid large blank vertical areas inside a form section.
- Form sections should show compact readiness status such as `Ready`, `Needs 2`, or `Blocked`, but the field area itself should show exactly which fields need attention.
- Step navigation should remain useful, but it must not be the only validation surface. The active section should show field-level status and a section-level summary.
- Date, time, appointment, currency, mileage, weight, dimensions, and rate fields should use domain-appropriate input sizing, prefixes/suffixes, and formatting labels.
- Autocomplete fields such as customer, carrier, shipper, consignee, origin, destination, and facility should clearly distinguish search, selected value, no results, loading, and create-new-disabled states.
- Notes and long free-text fields should use controlled heights, resize behavior where appropriate, and character or content guidance only when it helps operators.
- Multi-field rows such as origin/destination, pickup/delivery, equipment, rate, and accessorials should be grouped so the relationship is visible without turning each field into its own card.
- Preserve dark-theme readability: input backgrounds, borders, placeholders, labels, selected values, helper text, and validation text must have enough contrast.
- Focus states must be obvious on every field and must not rely on subtle border color alone.
- Form controls must not overlap the top command, left rail, step list, submit bar, or adjacent fields at 1440, 1280, 900, and 640 widths.
- Sticky submit or progress controls may be used when they improve long-form completion, but they must not hide fields, validation, or the global top actions.
- Do not use placeholder text as the only instruction. Placeholder text may show an example, but labels and helper text carry the meaning.
- Do not show raw enum names, API route names, database field names, provider payload keys, debug IDs, or engineering copy as field labels.
- Empty setup states such as no templates, no tenders, no configured locations, or no carriers should include a short operator-safe explanation and a clear disabled or secondary action if an existing route supports it.
- The New Load wizard should feel like a focused guided workflow: compact left step list, clear active section, formatted fields, inline readiness, and a submit area that states what remains before submission.

### Form Submit Bar Contract

- Long forms such as New Load should have a professional submit/status area that clearly states whether the record is ready, what remains, and what the next action will do.
- The submit bar may be sticky when it improves completion, but it must not obscure fields, validation text, step navigation, top command actions, or inspector content.
- Submit, save draft, reset, and secondary actions must be visually ranked. Submit is primary only when the form is actually ready or when disabled with a clear reason.
- Disabled submit must explain the missing requirements in operator-safe language such as `Needs customer and lane`, not raw validation keys.
- Save draft should be available only when an existing safe route-backed behavior supports it; otherwise the UI should not pretend draft persistence exists.
- Section readiness in the left step list and submit bar must match field-level validation. `Needs 2` in navigation should correspond to two visible field or section issues.
- The submit bar should preserve entered form data during validation failures and should not reset the active step unless the operator chooses to navigate.

### Density And Layout Mode Rules

- Define compact and standard density for route surfaces that operators use repeatedly. Compact should favor throughput; standard should favor readability.
- Default density should follow the route purpose. Tables, queues, and operations workspaces default compact or balanced; guided forms default standard with compact grouping.
- Density changes must not change data meaning, hide required fields, remove actions, or alter validation behavior.
- Table row heights, tab heights, input heights, inspector spacing, and modal spacing should use shared density tokens rather than one-off CSS values.
- Compact density should reduce padding and row height without clipping focus rings, validation text, helper text, icons, or badges.
- Standard density should still feel operational and should not turn work surfaces into oversized marketing cards.
- If route-level density preferences are persisted, use safe frontend preference storage only in this UI/UX pass unless a backend preference contract already exists.

### Empty, Loading, Error, And Skeleton Rules

- Loading states must preserve the expected layout size and should not collapse panels, tables, forms, inspectors, or step navigation.
- Do not render fake business rows, fake loads, fake customers, fake carriers, fake tasks, or fake form values as skeletons.
- Skeletons may show neutral structure only: rows, blocks, or control silhouettes that cannot be mistaken for real data.
- Empty states must be compact, operator-safe, and action-oriented when a safe action exists. Avoid giant blank panels and verbose onboarding copy.
- No-results states must distinguish filtered empty results from truly empty workspaces and should keep active filters visible.
- Error states must keep usable context visible when possible, provide a retry-safe action when supported, and never expose raw exceptions, status codes, SQL, provider payloads, or route internals.
- Degraded states must show what remains usable and which actions are paused, without clearing existing rows or form state unnecessarily.

### Modal, Drawer, And Sheet Rules

- Modals are for focused confirmation, bulk review, destructive actions, and short secondary workflows. They should not become full route replacements.
- Drawers or sheets are appropriate for mobile/narrow inspectors, support details, and contextual record details when a docked inspector cannot fit.
- Modals and sheets must trap focus while open, restore focus on close, support escape where safe, and keep screen-reader labels clear.
- Destructive confirmations must name the object, action, and consequence in concise operator language.
- Bulk review modals must summarize selected, eligible, skipped, blocked, and high-risk records before mutation.
- Avoid nested modals. If a second decision is needed, replace the current modal content or return the operator to the inspector.
- Modal and sheet widths should be constrained and responsive. They must not cover the left rail restore control or make the top command unusable unless intentionally modal.
- Support details drawers must not expose restricted data, raw provider payloads, credentials, tokens, SQL, stack traces, or debug internals to normal operators.

### Feedback And Toast Rules

- Use one shared action feedback language: clicked, pending, saved, failed, retry available, blocked, degraded, and validation required.
- Feedback should appear near the action context when possible: form submit bar for form issues, bulk toolbar for bulk actions, inspector for selected-record actions, and route-level banner for route load failures.
- Toasts may confirm transient success or failure, but they should not be the only place where critical validation, blocked state, or destructive-action results appear.
- Pending actions must prevent double-submit and preserve current filters, selected row, active step, and inspector context.
- Failed actions must provide retry-safe language and must not claim success, clear user input, or hide the failed control.
- Blocked actions must explain the safe next state in plain language without raw permission names or route names.
- Multiple feedback messages should not stack into visual noise. Prefer replacing related feedback in the same context.

### Mobile And Tablet Behavior Rules

- At narrow widths the product rail may be hidden by default, with a professional restore control and accessible overlay behavior.
- Docked inspectors should become sheets or stacked detail sections when there is not enough horizontal space.
- Tables should keep horizontal scroll inside the table region rather than forcing full-page horizontal scroll.
- Primary route actions may stack or move into a compact command row, but they must remain visible and keyboard reachable.
- Sticky submit bars, bulk bars, and mobile sheets must account for safe viewport height and must not hide focused inputs.
- Step navigation in New Load may become a horizontal stepper, compact list, or collapsible progress surface on narrow screens, but field validation must remain visible in the active section.
- Mobile and tablet layouts must preserve the same data and permission boundaries as desktop. Responsive changes are presentation-only.

### Search And Filter Behavior Rules

- Search fields should debounce route-backed queries when appropriate and must avoid request storms while typing.
- Active filters should produce visible chips or a clear active-count indicator.
- Clear-one and clear-all behavior must preserve the active saved view unless the operator explicitly resets the view.
- Filter bars should not resize the table or inspector unpredictably as chips appear and disappear.
- Saved views, density, columns, and filter state should preserve operator context when refreshing, paginating, selecting a row, or returning from detail routes where the route supports it.
- Filter labels and chips must use operator language, not raw query parameters or enum tokens.
- Empty filtered results should show `No matching results` style copy and keep filters editable.

### Design Token And Icon Discipline

- Use existing `--ops-*` design tokens where possible for colors, borders, radius, spacing, focus rings, table height, controls, panels, and state surfaces.
- Do not introduce random new palettes, one-off gradients, decorative glows, unrelated shadows, oversized rounded cards, or page-specific border radii unless the shared visual contract is updated.
- New controls should inherit the dark enterprise theme and the Load Boards/Operations visual language.
- Use the existing icon system if one is already available in the route. If adding an icon library later, prefer a restrained shared system such as lucide rather than ad hoc SVGs.
- Icon-only controls must have accessible names and tooltips or adjacent text where the meaning is not obvious.
- Icon-plus-text buttons are preferred for primary, destructive, export, refresh, retry, open, save, and submit actions when space allows.
- Module initials and two-letter codes are reserved for the left navigation rail and compact module identity markers. Do not use random initials as form, table, toolbar, or action icons.

### UI Performance And Motion Rules

- Rail collapse, inspector open/close, sheets, modals, and filter expansion should feel smooth but restrained. Avoid bouncy, decorative, or long animations.
- Rail animation must not cause table reflow storms, text overlap, flicker, or lost focus.
- Large tables should avoid rendering unnecessary hidden details, expanded inspectors, modals, or support sections for every row.
- Search, filter, density, and column changes should avoid expensive full-page redraws where a scoped update is enough.
- UI transitions must respect reduced-motion settings when available.
- Performance checks should focus on perceived operator speed: first usable paint, stable layout, responsive typing, smooth scrolling, and no janky rail or inspector motion.

### Sales-Ready Product Polish

- First-run and empty-account states must feel intentional. Real tenants with no loads, customers, carriers, templates, tenders, documents, or settings should see clear next setup actions without fake demo rows.
- Demo or sales data must be isolated to approved demo workspaces only. Never seed normal tenants with demo loads, fake customers, fake carriers, fake documents, or synthetic operational history.
- Standardize product naming across normal UI: `Saber TMS`, `Command Center`, `Load Boards`, `New Load`, `Loads`, `Tasks`, `Tracking`, `Documents`, `Customers`, `Carriers`, and `Locations`. Remove normal-operator references to feature library, starter, internal launch language, debug language, or engineering scope.
- Keep `Saber Launch` only where it is intentionally a plan, onboarding, or entitlement label. It must not make the product feel like a separate lesser TMS.
- Detail pages, wizard steps, and nested workflows need navigation confidence: clear page title, active left-rail state where applicable, detail context, back behavior, and breadcrumb or equivalent orientation when the route depth needs it.
- Locked, disabled, unavailable, or not-configured features must look intentional and professional. Use copy such as `Not available in this workspace`, `Requires setup`, or `No templates configured`, with a safe next action when one exists.
- Data trust indicators should be quiet but visible where they matter: last refreshed, saved/unsaved state, source freshness, sync state, STLoads availability, audit trail availability, and degraded/provider status.
- Logistics microcopy must use freight language instead of database language: pickup, delivery, lane, customer, carrier, shipper, consignee, tender, accessorial, appointment, POD, rate, margin where permitted, documents, tracking, and billing.
- Primary user flows should support a coherent buyer demo path: create load, select customer, define lane/stops, assign carrier, review rate/documents, post or manage Load Boards, track load, collect documents, and hand off to billing or closeout.
- Downloaded, exported, printed, and customer-facing surfaces must use paper styling with company identity, readable spacing, and no dark application chrome.
- Sale-ready visual QA must include every primary route and detail route: no overlapping text, no broken buttons, no browser-default controls, no raw route/debug copy, no mismatched spacing, no giant blank panels, no placeholder data, no clipped labels, and no hidden required actions.
- The product should feel coherent even with sparse real data. Empty states, setup states, and disabled states should sell confidence, not expose the underlying feature-library scaffolding.

### Action Hierarchy Rules

- Each route should have one obvious primary action at most. Secondary actions belong beside it, in the filter/tool row, or in the inspector.
- Dangerous, destructive, or irreversible actions belong in inspectors, confirmation flows, or bulk-review modals, never as casual first-screen buttons.
- Bulk actions appear only after selection and must summarize selected, eligible, skipped, and blocked counts.
- Export is a secondary action. It should never dominate the first screen or expose raw export internals.
- Technical, governance, support, route evidence, and release-readiness actions must be collapsed or admin-only.
- Links that navigate should look like product links. Controls that mutate state should look like buttons and provide clicked, pending, saved, failed, retry, or blocked feedback.
- Disabled actions must provide concise operator-safe reason text through visible adjacent copy, tooltip text, accessible label text, or inspector state.

### UI/UX Acceptance Criteria

- The left rail can be expanded and collapsed with mouse and keyboard.
- The left rail restore control remains visible and professional when the rail is hidden.
- Active route context remains clear in expanded, compact, and hidden rail states.
- Rail collapse does not create horizontal page scroll, overlapping text, hidden primary actions, or broken top command layout.
- `/operations` opens as a Command Center cockpit, not a feature-library card grid or release-evidence surface.
- Operations default view shows compact lanes, filters, work table, and right inspector without forcing the operator to interpret technical controls.
- Operations table defaults to priority, work, customer/carrier, owner, due, and next action.
- Assignment, escalation, snooze, request update, resolve, related records, activity, audit, and support details live in the inspector or explicit secondary surfaces.
- Normal operator UI contains no raw API routes, SQL, stack traces, provider payloads, deployment copy, debug copy, or feature-library language.
- Load Boards visual language remains the visual reference and is not regressed.
- Desktop, laptop, narrow desktop, and mobile-adjacent checks prove no overlapping UI at representative widths such as 1440, 1280, 900, and 640.
- Tables use sticky headers, stable row heights, constrained columns, and internal horizontal scroll.
- Inspector content remains usable with long text and does not push the table or left rail out of view.
- Keyboard focus is visible on rail controls, tabs, filters, rows, inspector actions, modals, and restore controls.
- Compact and standard density modes do not clip text, icons, focus rings, helper text, or validation messages.
- Loading, empty, no-results, degraded, denied, and request-failed states preserve layout and do not render fake data.
- Modals and sheets trap focus, restore focus, support safe escape behavior, and avoid nested modal flows.
- Action feedback appears in the correct context and uses shared clicked, pending, saved, failed, retry, blocked, and validation language.
- Search and filter chips preserve saved-view context, avoid layout jumps, and distinguish no-results from empty data.
- Existing `--ops-*` design tokens are used before adding page-specific colors, borders, radius, or shadows.
- Icon controls have accessible names and do not use random initials outside approved navigation/module markers.
- New Load and other enterprise forms use consistent label/control/helper/error formatting.
- Form fields do not rely on placeholders as labels and do not expose raw implementation names.
- Disabled, empty, and unconfigured form states explain the operator-safe reason.
- Required and invalid fields are visible at field level and summarized at section or submit level.
- Checkbox, toggle, select, date, currency, mileage, weight, dimension, and autocomplete fields use professional dark-theme formatting.
- Form layouts at 1440, 1280, 900, and 640 widths show no overlapping labels, fields, step navigation, submit controls, or top actions.
- New Load submit/status area states readiness, missing requirements, save-draft availability, submit disabled reason, and preserves input on validation failures.
- Rail, inspector, filter, modal, and form interactions remain responsive without visible jank, flicker, layout reflow storms, or lost focus.
- First-run empty accounts show setup-safe guidance without fake production data.
- Demo data appears only in approved demo workspaces and never normal tenants.
- Normal product UI uses consistent Saber TMS naming and freight/logistics microcopy.
- Detail routes and wizards provide orientation through title, active route state, back behavior, breadcrumb, or equivalent context.
- Locked, disabled, unavailable, and not-configured states look intentional and explain the safe next step.
- Key work surfaces show quiet data trust indicators where relevant.
- Print, export, download, and customer-facing documents use paper styling and company identity.
- A buyer demo path can be followed visually from New Load through customer/carrier/lane setup, Load Boards, tracking, documents, and billing/closeout handoff without raw/debug UI.

### Hard Scope Boundaries

This UI/UX pass must not introduce:

- new backend APIs
- database migrations
- permission model changes
- STLoads provider logic changes
- billing, subscription, or pricing behavior
- new business workflow semantics
- tenant-scope changes
- audit contract changes
- route documentation claims that are not backed by implementation
- production-readiness claims without matching tests and evidence

Existing route-backed behavior may be reorganized visually, hidden behind clearer hierarchy, or moved into shared route patterns. If a desired control lacks a safe existing route, it should be disabled, omitted, or recorded as future implementation scope rather than mocked.

### UI/UX Implementation Governance

- Implementation must proceed in pull-sized batches. Do not attempt the entire UI/UX cleanup as one broad restyle.
- A UI/UX batch is not complete until affected routes pass visual viewport checks, keyboard/focus checks, no-overlap checks, raw-copy checks, and targeted route tests.
- Do not begin broad route-by-route restyling until the shared shell, product rail, and form contracts are stable.
- Load Boards remains the visual reference. New UI should borrow its dark enterprise density, table-first hierarchy, restrained controls, and contextual inspector pattern before inventing a new language.
- The left rail is sacred product navigation. Collapse/expand behavior may improve it, but implementation must not remove its route inventory, replace it with route-owned navigation, or bury active-route context.
- New Load is protected scope. Form cleanup may improve layout, labels, helper text, validation visibility, disabled states, readiness, and submit presentation, but must not change load creation data semantics without separate approval.
- No fake production data may be added while polishing empty, loading, skeleton, demo, or sales-ready states.
- Every unavailable, disabled, locked, or unconfigured control introduced or restyled by this work must have an operator-safe reason.
- Existing `--ops-*` tokens, route structures, and proven Load Boards patterns must be used first. Add new abstractions only when they reduce drift, reduce meaningful duplication, or create a reusable product pattern.
- Each UI/UX batch must preserve tenant boundaries, permission behavior, route-backed data, audit behavior, and STLoads boundaries. Visual polish must not silently change business behavior.
