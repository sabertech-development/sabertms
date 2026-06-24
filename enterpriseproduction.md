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


#### EDI Tender Desk Tasks


#### Documents Workspace Tasks

- [ ] **UX-084:** Replace the empty Documents inspector with `No document selected` and guidance for preview, review status, related record, source, versions, audit, and actions.
- [ ] **UX-085:** Compact Document Templates primary tabs to `Templates`, `Rate Confirmations`, `Invoices`, `BOL`, and `Email`.
- [ ] **UX-090:** Replace browser-default checkbox blocks with dark-theme table checkboxes and visible focus states.

#### New Load Guided Build Tasks

- [ ] **New Load Rate Task 1:** Add a route-backed rate selector to the New Load guided build `Rate` step so operators can choose from matching approved active rates while building a load. The selector must behave like an enterprise dropdown/tab control with search, keyboard support, loading, no-match, denied, stale, and unavailable states.
- [ ] **New Load Rate Task 2:** Filter selectable rates by the in-progress load context: customer, carrier when selected, origin, destination, lane direction, mode, equipment, service level, commodity, hazmat, pickup/delivery dates, effective window, and company scope. Do not show expired, draft, rejected, archived, cross-company, or approval-pending rates as selectable for live load pricing.
- [ ] **New Load Rate Task 3:** Show enough operator context in each selectable rate option to choose safely: customer, carrier, lane, equipment, rate type, sell amount, permission-gated cost/margin, effective/expiration dates, source, accessorial/fuel indicators, conflict warning, and replacement/expiration warning.
- [ ] **New Load Rate Task 4:** Let operators choose `Use selected rate`, `No matching rate`, or `Request/enter spot rate` only where permissions and backend contracts allow. Manual spot entry must be permissioned, audited, and clearly separate from saved master rates.
- [ ] **New Load Rate Task 5:** When a rate is selected, attach the immutable rate id, version, pricing snapshot, effective window, accessorial/fuel references, selected actor, and timestamp to the load draft/create payload so later rate edits do not silently rewrite the created load's financial basis.
- [ ] **New Load Rate Task 6:** If the selected rate becomes stale, expired, superseded, permission-denied, or conflicted before load creation, block silent submission and show safe actions: refresh rates, choose another rate, duplicate as spot request where allowed, or save the load draft.
- [ ] **New Load Rate Task 7:** Support a route-backed `Create rate from load` or `Save as draft rate` handoff only when permissions allow. The handoff must carry customer, carrier, lane, mode, equipment, service level, pricing, effective date, notes, and evidence into the Rates workflow without creating an active approved rate automatically.
- [ ] **New Load Rate Task 8:** Update or confirm `apiroutes.md` for every New Load rate lookup, rate match, selected-rate snapshot, spot-rate, load-create, draft-save, and create-rate-from-load route touched. Run targeted New Load rate-step tests, Rates lookup tests, permission/redaction tests, stale-version tests, and no-overlap dropdown viewport checks only.


#### Rates Tabs, Buttons, API Wiring, And Middleware Batches

Complete these Rates batches in file order. Each batch is complete only when its frontend, backend, middleware/permission, audit/redaction, route documentation, and targeted checks are done together. Record every browser route and API route touched in `apiroutes.md` in the same batch that adds or changes the route. Remove the completed batch from this file only after implementation is complete, `apiroutes.md` is current, targeted checks pass, and the final handoff records the verification. Do not add fake/demo business rows. Keep route-backed data only. Preserve tenant boundaries, permissions, cost/margin redaction, CSRF, idempotency, audit evidence, stable errors, and the existing dark enterprise UI/UX language.

##### Rates Batch B - Filter Controls And Saved View Wiring

- [ ] **Rates Task 7:** Make every visible filter control functional: search rates, customer, carrier, lane, mode, equipment, effective status, approval state, and more filters.
- [ ] **Rates Task 8:** Back customer and carrier filters with safe route-backed selectors or existing lookup APIs, including loading, no-results, denied, and unavailable states without fake customers or carriers.
- [ ] **Rates Task 9:** Back lane filtering with origin, destination, market/region, lane direction, and zip/location fields where existing contracts allow; keep invalid lane combinations visible as validation, not silent failures.
- [ ] **Rates Task 10:** Move rate type, currency, owner, source, accessorial schedule, fuel rule, commodity, hazmat, service level, margin risk, created date, updated date, and import batch into `More filters`.
- [ ] **Rates Task 11:** Implement Saved Views as real persisted or existing shared views for tab, filters, sort, visible columns, density, and private/shared state; permission-redact saved views so they cannot reveal cost or margin to unauthorized users.
- [ ] **Rates Task 12:** Update or confirm `apiroutes.md` for every filter lookup, saved-view list, create, update, delete, apply, and reset route touched. Run targeted filter tests, saved-view tests, permission tests, and keyboard/focus checks only.

##### Rates Batch C - Pending Approval Governance Queue

- [ ] **Rates Task 13:** Implement the `Pending Approval` tab as the governance queue for submitted rates that cannot be used by rating, quoting, billing, or carrier pay until approved.
- [ ] **Rates Task 14:** Show submitter, submitted timestamp, approval SLA, required approver role, change summary, duplicate/overlap warnings, margin impact with redaction, evidence status, and next safe action.
- [ ] **Rates Task 15:** Wire approve, reject, and request-changes actions to backend mutations with CSRF, idempotency where needed, optimistic-concurrency/version checks, stable validation errors, and audit events.
- [ ] **Rates Task 16:** Enforce segregation of duties where required so the creator cannot approve their own rate; show operator-safe blocked reasons in the UI and API response.
- [ ] **Rates Task 17:** Update the inspector for pending rows with approval notes, version history, comparison to previous active rate, activity, audit, and allowed actions only.
- [ ] **Rates Task 18:** Update or confirm `apiroutes.md` for all approval queue, decision, version, audit, and evidence routes touched. Run targeted approval workflow tests, middleware permission tests, audit tests, and inspector tests only.

##### Rates Batch D - Expired, Renewal, And Historical Locking

- [ ] **Rates Task 19:** Implement the `Expired` tab for no-longer-usable rates with expiration date, replacement rate, last used date, historical usage, affected loads/invoices, renewal candidate state, and next action.
- [ ] **Rates Task 20:** Wire duplicate-as-new, renew, reactivate, and archive/restore actions only where allowed by backend rules and permissions; never mutate closed historical accounting records.
- [ ] **Rates Task 21:** Add historical lock and billing-closeout protection so rates used in closed periods show locked state, blocked reason, and audit evidence.
- [ ] **Rates Task 22:** Keep expired rates available for disputes, audit, historical rating explanation, and version review while preventing active rating usage unless explicitly reactivated through an allowed workflow.
- [ ] **Rates Task 23:** Update the inspector for expired rows with replacement linkage, usage history, invoices/loads impacted, renewal notes, version history, and safe actions.
- [ ] **Rates Task 24:** Update or confirm `apiroutes.md` for expired list, renewal, reactivation, replacement, usage, billing-lock, and version routes touched. Run targeted expired-rate tests, closeout-lock tests, audit tests, and no-regression active-rating checks only.

##### Rates Batch E - Draft Rate Workspace And New Rate Flow

- [ ] **Rates Task 25:** Implement the `Drafts` tab as a real draft workspace for user-owned or team-owned incomplete rates that are not usable by rating, quoting, load creation, billing, or carrier pay.
- [ ] **Rates Task 26:** Wire `New Rate` to a focused create workflow with manual entry, required-field validation, save draft, submit for approval, duplicate from existing rate, attach evidence, and disabled reasons when permissions or setup are missing. The workflow must support adding and saving multiple manual rates in one session through `Add another rate`, `Save all drafts`, `Submit all for approval`, row-level validation, and partial-success review without silently dropping failed rows.
- [ ] **Rates Task 27:** Support draft validation for customer, carrier, lane, mode, equipment, effective window, sell, cost, currency, rate basis, minimum/maximum charge, fuel rule, accessorial schedule, commodity, hazmat, service level, and notes.
- [ ] **Rates Task 28:** Add draft conflict detection for duplicate or overlapping customer/carrier/lane/equipment/effective-window records before submission.
- [ ] **Rates Task 29:** Keep draft autosave or save-draft behavior route-backed only; if no safe persistence route exists, the UI must not pretend drafts persist.
- [ ] **Rates Task 30:** Update or confirm `apiroutes.md` for draft list, create, batch create/save, update, submit, batch submit, duplicate, evidence, validation, and delete/archive routes touched. Run targeted draft workflow tests, multi-rate manual save tests, form validation tests, middleware tests, partial-success tests, and no-fake-data checks only.

##### Rates Batch F - Import Review And Bulk Apply

- [ ] **Rates Task 31:** Implement `Import Review` as the CSV/bulk-import control room with upload, validation results, accepted rows, rejected rows, duplicate rows, overlap conflicts, missing required fields, and margin warnings.
- [ ] **Rates Task 32:** Wire import validation to return validation-only results, row-level errors, accepted/rejected counts, validation token, duplicate/overlap evidence, and safe rejected-row download when supported.
- [ ] **Rates Task 33:** Wire import apply so it requires the matching validation token, revalidates the exact company and file bytes, creates pending or draft durable rates according to policy, skips/blocks conflicts as documented, and writes audit evidence.
- [ ] **Rates Task 34:** Add import batch history with source filename, actor, timestamp, counts, status, apply token state, created rate ids, skipped rows, and failed rows without leaking restricted data.
- [ ] **Rates Task 35:** Keep import review inspector row-aware: selected import row, validation error, duplicate candidate, overlap candidate, proposed normalized rate, and allowed actions.
- [ ] **Rates Task 36:** Update or confirm `apiroutes.md` for import validate, import apply, import batch list/detail, rejected-row export, and import audit routes touched. Run targeted import parser tests, validation tests, permission tests, audit tests, and empty/header export checks only.

##### Rates Batch G - Inspector, Details, Activity, And Support Details

- [ ] **Rates Task 37:** Make the right inspector fully route-backed for no selection, selected rate, selected import row, selected saved view, and selected approval item states.
- [ ] **Rates Task 38:** For selected rates, show summary, customer, carrier, lane, mode, equipment, pricing, accessorials, fuel rule, effective window, approval state, version, usage, documents/evidence, activity, audit, conflicts, support details, and allowed actions.
- [ ] **Rates Task 39:** Permission-gate or redact cost, margin, carrier pay, benchmark, sensitive notes, restricted evidence, support diagnostics, and internal correlation details in both UI and API responses.
- [ ] **Rates Task 40:** Wire version history and activity timeline to real backend data with actor, timestamp, operation, safe field summary, approval event, import event, export event, and correlation evidence where permitted.
- [ ] **Rates Task 41:** Add support details as an admin/support-only collapsed panel with diagnostics useful for troubleshooting but no SQL, stack traces, credentials, tokens, provider payloads, or unrestricted private data.
- [ ] **Rates Task 42:** Update or confirm `apiroutes.md` for detail, version history, activity, evidence, support diagnostics, and permission-redacted inspector routes touched. Run targeted inspector tests, redaction tests, audit/activity tests, and accessibility checks only.

##### Rates Batch H - Rating Usage, Conflict Detection, And Quote Promotion

- [ ] **Rates Task 43:** Connect rates to route-backed usage visibility so operators can see where a rate was used without exposing unauthorized load, invoice, customer, carrier, cost, or margin details.
- [ ] **Rates Task 44:** Implement duplicate and overlap detection across customer, carrier, origin, destination, lane direction, mode, equipment, effective dates, rate basis, and source; show operator-safe conflict warnings before create, update, approve, or import apply.
- [ ] **Rates Task 45:** Add rating explanation context so selected rates can explain why they matched or did not match a lane/equipment/effective-date scenario.
- [ ] **Rates Task 46:** Add test-rate simulator or rate preview workflow only if backed by safe APIs; it must not create loads, invoices, carrier payments, or fake usage.
- [ ] **Rates Task 47:** Wire quote-promotion context so quote-originated rates can show source quote, promotion state, approval state, and usage limits when supported.
- [ ] **Rates Task 48:** Update or confirm `apiroutes.md` for usage, conflict detection, rating explanation, simulator, and quote-promotion routes touched. Run targeted conflict tests, simulator tests, usage-redaction tests, and route-doc checks only.

##### Rates Batch I - Middleware, Permissions, Audit, And Tenant Boundary Freeze

- [ ] **Rates Task 49:** Centralize Rates middleware expectations for authenticated session, tenant/company scope, route permission, cost/margin permission, write permission, approve permission, export permission, support diagnostics permission, CSRF, idempotency, and stable error response shape.
- [ ] **Rates Task 50:** Ensure every Rates list, detail, create, update, approve, import, export, saved-view, usage, support, and activity route enforces company scope and never returns cross-tenant rows.
- [ ] **Rates Task 51:** Ensure cost and margin redaction is enforced server-side first and reflected consistently in table, inspector, export, saved views, import review, version history, support details, and activity.
- [ ] **Rates Task 52:** Add or verify audit events for list, detail, create, update, approve, reject, request changes, expire, reactivate, duplicate, import validate, import apply, export, saved-view changes, support diagnostics view, and denied actions.
- [ ] **Rates Task 53:** Add final release blockers for raw API copy, fake rows, route-doc drift, missing permission denial, cross-company leakage, unredacted cost/margin, missing audit, missing CSRF, missing idempotency, and broken empty states.
- [ ] **Rates Task 54:** Update or confirm `apiroutes.md` for all middleware-affected Rates routes and documented permissions. Run targeted middleware tests, tenant-isolation tests, redaction tests, audit tests, and route-doc contract checks only.

##### Rates Batch J - Final UI Freeze, Accessibility, And Removal Gate

- [ ] **Rates Task 55:** Perform the final Rates UI freeze pass across `Active`, `Pending Approval`, `Expired`, `Drafts`, `Import Review`, `Saved Views`, filters, table, inspector, modals, drawers, exports, and disabled states.
- [ ] **Rates Task 56:** Verify every visible Rates button, tab, filter, table action, row action, inspector action, modal action, drawer action, export action, import action, approval action, and saved-view action either works through a route-backed API or is disabled/omitted with an operator-safe reason.
- [ ] **Rates Task 57:** Verify desktop, laptop, narrow, and mobile-adjacent layouts have no overlapping text, no raw concatenated labels, no page-wide horizontal scroll outside the table, stable focus order, accessible names, visible focus states, and usable keyboard operation.
- [ ] **Rates Task 58:** Verify empty, loading, no-results, denied, degraded, failed, stale-version, conflict, approval-blocked, import-failed, export-empty, and support-denied states preserve context and never expose SQL, stack traces, tokens, credentials, route internals, or provider payloads.
- [ ] **Rates Task 59:** Confirm `apiroutes.md` includes every final Rates browser route and API route touched during the freeze, including any saved-view, lookup, import batch, support, usage, version, activity, and export routes.
- [ ] **Rates Task 60:** Run targeted final Rates checks only: frontend Rates route tests, backend finance-rates tests, middleware permission tests, route-doc checks, redaction/export tests, import tests, approval tests, saved-view tests, and focused viewport/accessibility checks. Remove this batch and all completed Rates batches from `enterpriseproduction.md` only after completion is verified.

##### Rates Batch K - Calculation, Precedence, Performance, And Operations Freeze

- [ ] **Rates Task 61:** Define and wire rate calculation rules for flat, per-mile, per-hundredweight, per-pallet, per-stop, minimum-charge, maximum-charge, rounding, unit system, currency, and locale behavior; keep calculation previews route-backed and permission-redacted.
- [ ] **Rates Task 62:** Define and enforce rate matching precedence across customer-specific, carrier-specific, lane, region, tariff, contract, spot, quote-promoted, mode, equipment, commodity, hazmat, service-level, effective-date, and fallback rates; show tie-breaker explanations when multiple rates match.
- [ ] **Rates Task 63:** Complete accessorial and fuel surcharge depth: schedule linking, customer-bill vs carrier-pay separation, fuel table/rule linking, permission-redacted buy-side values, and approval/evidence requirements for accessorial or fuel changes.
- [ ] **Rates Task 64:** Complete document and evidence workflow for contracts, rate sheets, email approvals, customer agreements, carrier agreements, import source files, approval notes, retention state, redaction state, and evidence-required approval blockers.
- [ ] **Rates Task 65:** Document and test stable API consumer contracts for quoting, load creation, billing, carrier pay, rating preview, disputes, and historical rating; define no-match, multi-match, expired-match, permission-redacted, and stale-version outcomes.
- [ ] **Rates Task 66:** Add bulk action workflows outside import for submit for approval, approve/reject where allowed, expire, renew, assign owner, archive/reactivate, export selected, and conflict review; summarize selected, eligible, skipped, blocked, and high-risk rows before mutation.
- [ ] **Rates Task 67:** Add performance budgets for large rate books: indexed filters, cursor/pagination behavior, bounded limits, saved-view query safety, export size limits, import size limits, slow-query protection, and operator-safe degraded states.
- [ ] **Rates Task 68:** Add retention and legal-hold behavior for expired rates, superseded versions, import batches, evidence files, audit trails, dispute-linked rates, closed-period rates, and export records.
- [ ] **Rates Task 69:** Add an operations runbook surface or support-only workflow for broken imports, stuck approvals, incorrect uploads, duplicate conflicts, failed exports, permission/redaction questions, rate-match disputes, and rollback/recovery decisions.
- [ ] **Rates Task 70:** Add the final acceptance matrix proving every Rates tab, button, filter, table action, inspector action, modal/drawer, import/export path, approval path, calculation path, precedence path, redaction path, audit path, middleware path, and route-doc entry is covered. Update or confirm `apiroutes.md` for every route touched by this batch, then run targeted calculation, precedence, accessorial/fuel, evidence, consumer-contract, bulk-action, performance, retention, runbook, and acceptance-matrix checks only. Remove this batch from `enterpriseproduction.md` only after completion is verified.

##### Rates Batch L - Recovery, Notifications, Ownership, And Observability Freeze

- [ ] **Rates Task 71:** Define and enforce the Rates deletion policy: approved, used, imported, closed-period, disputed, or evidence-linked rates cannot be hard-deleted; use archive, expire, supersede, restore, or legal hold with audit evidence instead.
- [ ] **Rates Task 72:** Add route-backed rollback, restore, and supersede workflows for bad approvals, incorrect manual edits, and bad imports; preserve version history, tenant scope, approval rules, closed-period protection, and audit evidence.
- [ ] **Rates Task 73:** Add notification event contracts for approval requested, approval rejected, request changes, rate expiring soon, renewal due, import validated, import failed, import applied, conflict detected, export completed, export failed, rollback completed, and support intervention needed.
- [ ] **Rates Task 74:** Add an expiration and renewal operations queue for rates expiring in configured windows such as 7, 14, 30, 60, and 90 days; support owner assignment, renewal state, replacement link, blocked reason, and safe next action.
- [ ] **Rates Task 75:** Complete rate ownership and assignment workflows for owner, team queue, reassignment, watcher/subscriber state, assignment audit, and workload filters without exposing unauthorized customer, carrier, cost, or margin details.
- [ ] **Rates Task 76:** Define external and internal API boundaries for Rates consumers, including quoting, load creation, billing, carrier pay, customer portal, carrier portal, EDI, reporting, and rating engines; document API versioning, backwards compatibility, permission redaction, and unsupported external mutation paths.
- [ ] **Rates Task 77:** Complete concurrency and stale-edit UX so simultaneous edits show changed fields, latest version, safe reload, duplicate-as-draft, abandon changes, or resubmit paths without silent overwrite.
- [ ] **Rates Task 78:** Add data migration and backfill readiness checks for existing rates: missing required fields, malformed rows, duplicate/overlap windows, missing customer or carrier links, invalid dates, bad currency, unsupported mode/equipment, missing accessorial/fuel links, and unsafe margin visibility.
- [ ] **Rates Task 79:** Add observability for Rates route health, import failures, approval bottlenecks, export failures, slow queries, permission denials, conflict counts, rating no-match events, stale edit conflicts, rollback events, and redaction decisions; expose only operator-safe support summaries.
- [ ] **Rates Task 80:** Add bad-import disaster recovery: identify import batch, preview affected rates, archive/supersede created rates, preserve audit and evidence, notify affected owners, block unsafe rollback for closed/disputed records, and document every touched route in `apiroutes.md`. Run targeted deletion-policy, rollback, notification, renewal, ownership, API-boundary, concurrency, migration, observability, and bad-import recovery checks only. Remove this batch from `enterpriseproduction.md` only after completion is verified.


#### IFTA Production Freeze Batches

Complete these IFTA batches in file order. Each batch is complete only when its frontend, backend, middleware/permission, audit/redaction, route documentation, and targeted checks are done together. Record every browser route and API route touched in `apiroutes.md` in the same batch that adds or changes the route. Remove each completed batch from this file only after implementation is complete, `apiroutes.md` is current, targeted checks pass, and the final handoff records the verification. Do not add fake/demo business rows. Keep route-backed data only. Preserve tenant boundaries, permissions, restricted IFTA redaction, CSRF, idempotency, audit evidence, stable errors, and the existing dark enterprise UI/UX language. Run only targeted checks for the batch being completed.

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
