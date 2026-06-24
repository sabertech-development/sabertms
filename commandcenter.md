# Command Center Production Completion Plan

This file tracks the missing Command Center work needed to make the Operations and Saber TMS command surfaces fully functional. Complete one batch at a time in file order. Remove a batch only after implementation is complete, `apiroutes.md` records every browser and API route touched, targeted checks pass, and the final handoff names the completed batch, changed files, route documentation, checks, and remaining risk.

Do not add fake or demo business rows. Do not commit, push, deploy, or run broad builds/compiles from these batches unless explicitly requested. Run only targeted checks for the selected batch. Preserve authenticated Saber sessions, tenant/company boundaries, route permissions, CSRF on mutations, idempotency on retryable writes, audit evidence, stable redacted errors, and restricted-data redaction. Follow the dark enterprise UI/UX hierarchy: compact summaries, route-backed tables, filters, contextual right inspector, collapsed support details, no raw/debug copy, no overlapping controls, and no feature-library card grids in normal operator workflows.

## Current Gap Summary

- Current status: **not production-freeze ready**. Treat the Command Center as a scaffold until the batches below prove real backend-owned data, real route-backed controls, real permission enforcement, real redaction, real mutation safety, and targeted acceptance checks.
- Prior source-marker or route-documentation-only work is not sufficient for freeze. A batch can be removed only when the visible behavior works end to end against real route-backed contracts or a deliberately unavailable state is implemented with a safe reason.
- The `/tms` product shell shows a full module rail, but many module buttons only set local `active_module` state and fall through to a readiness panel.
- The readiness panel renders disabled preview actions instead of opening real route-backed Command Center, Search, Dashboard, Loads, Tasks, Load Boards, Tracking, Documents, and Finance workspaces.
- Enterprise routes such as `/operations`, `/dashboard`, `/search`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, and `/document-templates` are registered, but the shell does not consistently navigate to them or embed their functional panels.
- The product must decide and implement one consistent model: route navigation from the shell, embedded shell panels, or a deliberate hybrid with explicit rules.
- Every visible module card, tab, button, filter, action, inspector link, export, saved view, and refresh control must either perform a real permitted action or render a clear permission-safe disabled state.
- The Command Center must not be frozen while it is only a visual scaffold, local-state shell, source-marker test, or mocked/readiness-card surface.

## Completion Rules

- Complete exactly one batch at a time unless explicitly told to continue.
- Update `apiroutes.md` in the same batch with every browser route and API route touched, added, changed, or confirmed.
- Remove the completed batch from this file only after targeted verification passes.
- If unrelated changes from other agents exist, preserve them.
- If a route or contract is missing, implement only the minimum route needed for the active batch and document it in `apiroutes.md`.
- Never expose admin internals, provider payloads, raw STLoads payloads, webhook internals, SQL, stack traces, secrets, Stripe internals, margin/cost internals, IBM, Docker, deploy, commit, or git push behavior to normal customer/operator sessions.

## Batch 1 - Scaffold Audit And Freeze Reset

- [ ] Audit the current `/tms`, `/operations`, `/dashboard`, `/search`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, and `/document-templates` Command Center touchpoints and classify each visible control as real route-backed, local-only scaffold, dead control, permission-blocked, or intentionally unavailable.
- [ ] Remove or clearly mark any source-marker-only, readiness-card-only, or local-state-only behavior that was previously treated as complete.
- [ ] Document the chosen Command Center functional model: direct browser navigation, embedded route-backed panels, or a hybrid with explicit rules for each module.
- [ ] Ensure normal operators do not see Feature Library language, builder/internal copy, raw API paths, preview-only controls, or disabled fake actions.
- [ ] Update `apiroutes.md` with the audited browser route inventory, API route inventory, and scaffold/unavailable states for every touched or confirmed route.
- [ ] Run targeted scaffold-audit checks, visible-control inventory checks, dead-control checks, route-doc checks, and no-internal-copy checks only.

## Batch 2 - Real Work Queue Backend Contract

- [ ] Implement or verify one backend-owned Command Center queue contract that returns real work from route-backed source systems only; no fake rows, placeholder rows, demo rows, or frontend-synthesized business records.
- [ ] Source queue rows from Loads, Tasks, Tracking, Load Boards/STLoads, Documents, EDI/Tenders, LTL Orders, Billing/Accounting, customer follow-ups, carrier follow-ups, and support follow-ups where real source routes exist.
- [ ] Every queue row must include stable `item_id`, source module, source record id, display title, customer/carrier context, owner, priority, severity, due/SLA state, blocker state, next action, permitted browser route, allowed-action metadata, redaction state, source freshness, and dedupe key.
- [ ] Backend aggregation must preserve tenant/company scope, route permissions, strictest-source redaction, deterministic ordering, cursor pagination, and stable degraded-source errors.
- [ ] Missing source systems must return explicit degraded/unavailable source metadata, not blank tables or fake work.
- [ ] Update `apiroutes.md` for `GET /api/operations/command-center`, source route dependencies, response fields, redaction behavior, degraded-source behavior, and pagination metadata.
- [ ] Run targeted queue-contract tests, tenant-boundary tests, source aggregation tests, no-fake-row checks, redaction checks, degraded-source checks, and route-doc checks only.

## Batch 3 - Backend Filters, Sorting, Pagination, And Saved Query State

- [ ] Make every visible Command Center filter backend-honored or remove/hide it behind an unavailable state with a specific reason.
- [ ] Backend must support or explicitly reject with stable safe errors: search text, owner, module, severity, due window, blocker state, assignment state, customer priority, saved view, sort, limit, and cursor.
- [ ] Filter state must update route-backed query state and survive refresh, back/forward, saved-view restore, and pagination where supported.
- [ ] Cursor pagination must never silently truncate work; next/previous controls must preserve filters, sort, selected row where possible, and source-module context.
- [ ] Saved view query state must store operator search text safely, persist only allowlisted filters, and avoid leaking restricted/internal fields.
- [ ] Update `apiroutes.md` with every supported query parameter, default, allowlist, cursor rule, saved-view field, validation error, and route dependency touched or confirmed.
- [ ] Run targeted query/filter tests, URL state tests, saved-view round-trip tests, cursor tests, invalid-filter tests, no-client-only-filter checks, and route-doc checks only.

## Batch 4 - Production Queue Table UI

- [ ] Replace scaffold/readiness table behavior with a production table backed by `GET /api/operations/command-center` and real queue rows.
- [ ] Table columns must cover priority, work, customer/carrier, owner, due/SLA, status/blocker, source module, next action, redaction state, and row selection.
- [ ] Row selection must use stable item identity and preserve selected context across refresh, filters, pagination, and stale/deleted-row reconciliation where possible.
- [ ] Table empty, loading, denied, degraded, stale, and high-volume states must use operator-safe copy and no raw/debug text.
- [ ] Keep table density compact, row height stable, text non-overlapping, horizontal overflow contained, and mobile/laptop behavior readable.
- [ ] Update `apiroutes.md` for browser `/operations`, table route dependencies, selected-row route state, pagination behavior, degraded states, and every API route touched or confirmed.
- [ ] Run targeted table rendering checks, row-selection checks, empty/denied/degraded checks, high-volume scroll checks, no-overlap source/style checks, and route-doc checks only.

## Batch 5 - Right Inspector And Selected Work Hydration

- [ ] Selecting a real queue row must hydrate the right inspector from route-backed APIs, not only from embedded list-row data.
- [ ] Inspector must include safe record summary, blockers, allowed actions, related records, activity, audit, support details, source freshness, redaction state, and stale/degraded indicators.
- [ ] Add empty inspector state: `No work selected`, with concise guidance and no raw/internal copy.
- [ ] Wire related-record links only to permitted browser routes such as `/loads/:load_id`, `/tasks/:task_id`, `/documents/:document_id`, `/load-boards/:post_id`, `/ltl-orders/:order_id`, or permission-safe blocked states.
- [ ] Load additional inspector data through `source-summary`, `related-records`, `permitted-actions`, `activity`, `audit`, `audit/export`, and permissioned support-detail routes where those routes exist.
- [ ] Keep support details collapsed by default and hide provider/internal diagnostics from normal operators.
- [ ] Update `apiroutes.md` for selected-row hydration, related records, activity, audit, export, support details, and browser routes touched or confirmed.
- [ ] Run targeted inspector selection tests, hydration-route tests, redaction tests, related-link tests, support-detail permission tests, and empty/denied/degraded state checks only.

## Batch 6 - Command Center Work Actions

- [ ] Wire permitted row actions: assign owner, mark reviewed, escalate, snooze, request update, resolve exception, retry handoff, exception handoff, create linked task, and bulk review where supported.
- [ ] Every mutation must require authenticated session, tenant/company scope, route permission, CSRF, idempotency where retryable, optimistic concurrency where needed, stable validation errors, and audit evidence.
- [ ] Show only allowed actions for the selected record; blocked actions need operator-safe reasons.
- [ ] Add confirm/review flows for destructive, irreversible, external-provider, STLoads, or bulk actions.
- [ ] Preserve partial-success review for bulk actions and never silently drop failed rows.
- [ ] Update `apiroutes.md` for every mutation route, permitted-action route, and browser control touched.
- [ ] Run targeted action tests, permission middleware tests, CSRF/idempotency tests, audit tests, and partial-success tests only.

## Batch 7 - Search And Dashboard Cross-Surface Wiring

- [ ] Make Command Center, Dashboard, and Search feel like one operations tri-surface instead of disconnected pages.
- [ ] Global search and Command Center search must route to `/search` or an in-place query according to the Batch 1 model.
- [ ] Dashboard cards and exceptions should drill into Command Center queues, Search results, or permitted record detail routes.
- [ ] Command Center rows should link back to Dashboard context only when the Dashboard route can render a meaningful state.
- [ ] Preserve distinct purposes: Dashboard summarizes, Search finds, Command Center acts.
- [ ] Update `apiroutes.md` for `/dashboard`, `/search`, `/operations`, `GET /api/search`, `GET /api/dashboard`, and all cross-surface routes touched or confirmed.
- [ ] Run targeted tri-surface navigation tests, search-query tests, dashboard drill-in tests, and route-doc drift checks only.

## Batch 8 - Load, Task, Tracking, Load Board, Document, And EDI Work Sources

- [ ] Ensure Command Center queue items can be sourced from Loads, Tasks, Tracking, Load Boards, Documents, EDI/Tenders, LTL Orders, Billing, and carrier/customer follow-ups.
- [ ] Each source item needs a stable source type, source id, display title, owner, priority, blocker state, due window, next action, and permitted related route.
- [ ] Backend aggregation must preserve tenant boundaries and must not leak restricted data across modules.
- [ ] Frontend source badges and filters must use operator-facing labels, not enum/debug values.
- [ ] Missing or degraded source systems should produce safe degraded states, not blank tables or fake work.
- [ ] Update `apiroutes.md` for all source APIs, related browser routes, and aggregation routes touched or confirmed.
- [ ] Run targeted source aggregation tests, redaction tests, degraded-source tests, and related-route tests only.

## Batch 9 - Saved Views, Exports, Alerts, And Preferences

- [ ] Wire saved views for queue lane, filters, sort, visible columns, density, and private/shared state.
- [ ] Wire export controls for current filtered results with permission-aware columns, redacted restricted fields, actor/company/timestamp metadata, and empty-export handling.
- [ ] Wire alert or subscription controls only where backend routes exist; otherwise render a permission-safe unavailable state with no fake alert creation.
- [ ] Preserve user preferences such as density, selected saved view, and rail state using the existing safe storage pattern or route-backed preference contract.
- [ ] Update `apiroutes.md` for saved-view, export, alert, preference, and download routes touched or confirmed.
- [ ] Run targeted saved-view tests, export redaction tests, alert permission tests, preference persistence tests, and no-raw-download-link checks only.

## Batch 10 - Middleware, Permissions, Redaction, And Audit Gate

- [ ] Confirm every Command Center browser route and API route has an explicit permission policy.
- [ ] Add or verify middleware for authenticated session, company scope, route permission, CSRF on mutations, idempotency on retryable mutations, rate limiting where appropriate, and stable redacted error envelopes.
- [ ] Ensure Search Quality and admin/restricted operations are hidden or blocked for normal users.
- [ ] Redact restricted cost, margin, provider, customer-private, carrier-private, diagnostics, and audit-only fields consistently in list, inspector, export, and error states.
- [ ] Record audit events for view, action, export, denied action, redaction, bulk review, and support diagnostic access where required.
- [ ] Update `apiroutes.md` with permission, CSRF, idempotency, audit, and redaction notes for every touched route.
- [ ] Run targeted middleware tests, permission matrix tests, redaction tests, audit tests, and stable-error tests only.

## Batch 11 - UI/UX Cleanup And Accessibility

- [ ] Remove dead-tab affordances, disabled fake action stacks, duplicate navigation, raw readiness copy, feature-library language, and any placeholder text visible to normal operators.
- [ ] Align the Command Center shell with the enterprise dark hierarchy: compact header, route-backed summary, queue tabs, filter row, table, and inspector.
- [ ] Ensure rail, command cards, table, filters, inspector, modals, exports, and action menus do not overlap at desktop, laptop, and narrow widths.
- [ ] Add or verify accessible names, visible focus states, keyboard operation, focus restoration after actions, reduced-motion behavior, and screen-reader-friendly empty/denied/degraded states.
- [ ] Keep icon buttons semantic and do not use large rounded text pills where a normal icon/control pattern exists.
- [ ] Update `apiroutes.md` only for any route touched while cleaning UI behavior.
- [ ] Run targeted accessibility tests, keyboard tests, source/style no-overlap checks, and visual contract checks only.

## Batch 12 - Production Freeze Acceptance Gate

- [ ] Create or update a Command Center acceptance gate that verifies no visible module card, tab, button, filter, inspector link, export, saved view, refresh, or row action is a dead control.
- [ ] Gate must verify route documentation in `apiroutes.md` against frontend calls, backend routes, smoke-covered mocked routes, permission metadata, CSRF/idempotency requirements, audit notes, and redaction notes.
- [ ] Gate must fail on undocumented implemented routes, stale documented routes, raw API links in normal UI, debug copy, fake rows, unguarded mutations, missing audit evidence, missing denied states, and visible disabled placeholder actions without a reason.
- [ ] Add final targeted checks for `/tms`, `/operations`, `/dashboard`, `/search`, `/loads`, `/tasks`, `/load-boards`, `/tracking`, `/edi`, `/documents`, and `/document-templates` as applicable to the implemented model.
- [ ] Confirm Command Center scope can freeze with only production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, visual-regression, accessibility, or live-stability exceptions afterward.
- [ ] Update `apiroutes.md` with the acceptance-gate route documentation and final confirmed route inventory.
- [ ] Run only targeted acceptance checks for the Command Center gate. Do not run full builds, full test suites, cargo compile, cargo check, npm build, deployment commands, or broad compile commands.

## Batch 13 - Role-Based Command Center Views

- [ ] Define and implement role-aware Command Center views for dispatcher, manager, finance/billing, tracking, support/admin, read-only operator, and auditor personas.
- [ ] Each role must receive the correct default queue lane, visible columns, summary metrics, inspector sections, allowed actions, exports, redactions, and denied states.
- [ ] Finance/billing views must hide cost, margin, carrier-pay, invoice, and customer-credit details unless the authenticated permissions explicitly allow them.
- [ ] Support/admin views may expose support diagnostics only behind permissioned, collapsed details with redacted provider evidence and audit access logging.
- [ ] Read-only and auditor views must allow route-backed review, filters, detail inspection, and exports only where permitted, with no mutation controls.
- [ ] Update `apiroutes.md` with every role-sensitive browser route, API route, permission note, export route, and inspector route touched or confirmed.
- [ ] Run targeted role matrix tests, permission-denial tests, redaction tests, read-only/auditor tests, and route-doc checks only.

## Batch 14 - Notifications And Escalation Workflows

- [ ] Implement or verify notification triggers for SLA breach, owner assignment, manager escalation, shift handoff, customer follow-up, carrier follow-up, document blocker, billing blocker, failed STLoads handoff, and degraded-source recovery.
- [ ] Define notification channels supported in this batch: in-app only, email, messages, support queue, or existing task queue. Unsupported channels must render as unavailable without fake sends.
- [ ] Every notification must include company scope, actor, source item, recipient, trigger reason, safe summary, timestamp, delivery state, retry state, and audit evidence.
- [ ] Add escalation routing rules for unassigned work, overdue work, repeated failed actions, failed provider handoffs, and manager-review queues.
- [ ] Preserve idempotency for retryable notification or escalation mutations so duplicate clicks do not create duplicate work.
- [ ] Update `apiroutes.md` for notification list/create/update/test routes, escalation routes, task/message integration routes, and audit routes touched or confirmed.
- [ ] Run targeted notification tests, escalation routing tests, idempotency tests, delivery-state tests, audit tests, and no-fake-send checks only.

## Batch 15 - Real-Time Freshness And Concurrency

- [ ] Add or verify freshness metadata for queue load, row source, inspector hydration, permitted actions, related records, saved views, exports, and source-system health.
- [ ] Detect stale rows, changed rows, deleted rows, reassigned rows, resolved rows, and rows acted on by another user while the current operator is reviewing them.
- [ ] Add optimistic update rollback and safe conflict messages for assignment, review, escalation, snooze, resolution, handoff retry, bulk review, and linked-task creation.
- [ ] Pause or reconcile auto-refresh during keyboard navigation, active form edits, modal review, bulk review, and pending mutations without losing selected-row context.
- [ ] Backend mutations must validate row version, source version, or action token where available and return stable conflict errors when stale.
- [ ] Update `apiroutes.md` for version/concurrency fields, refresh routes, mutation conflict behavior, and freshness metadata touched or confirmed.
- [ ] Run targeted stale-row tests, optimistic rollback tests, auto-refresh tests, mutation conflict tests, selected-row reconciliation tests, and stable-error checks only.

## Batch 16 - Work Item Identity, Taxonomy, And Governance

- [ ] Define stable Command Center work item identity across source module, source record id, blocker type, due window, ownership, customer/carrier context, and dedupe key.
- [ ] Implement or verify duplicate work item suppression so the same load/task/document/handoff blocker does not appear as multiple unrelated queue items.
- [ ] Define priority calculation rules using severity, SLA, due date, customer priority, revenue impact, source health, retry count, and manager override where permitted.
- [ ] Define blocker taxonomy for missing document, stale tracking, failed handoff, billing hold, ownership blocked, carrier/customer follow-up, EDI tender exception, LTL intake issue, compliance hold, and degraded source.
- [ ] Define ownership fallback rules for unassigned work, unavailable owner, overloaded owner, closed shift, missing team, and support-routed exceptions.
- [ ] Update `apiroutes.md` for taxonomy fields, priority fields, dedupe behavior, owner fallback behavior, and source aggregation routes touched or confirmed.
- [ ] Run targeted identity tests, dedupe tests, priority calculation tests, blocker taxonomy tests, owner fallback tests, and no-debug-enum-copy checks only.

## Batch 17 - Incident Mode And Emergency Operations

- [ ] Add or verify incident-mode handling for STLoads outage, tracking provider outage, EDI outage, document service degradation, billing/accounting freeze, search index degradation, and dashboard/command aggregation degradation.
- [ ] Incident mode must visibly adjust Command Center summary, queue filters, disabled actions, inspector guidance, exports, and support details without exposing raw provider payloads.
- [ ] Support/admin users with permission may start, update, and end incident mode with reason, affected modules, expected operator behavior, disabled actions, audit evidence, and rollback notes.
- [ ] Emergency controls must fail closed for risky bulk actions, external-provider mutations, STLoads pushes/retries, irreversible closeout actions, and destructive exports when incident rules require it.
- [ ] Normal operators must see clear safe next actions such as retry later, assign support, create task, hold dispatch, or continue with unaffected work.
- [ ] Update `apiroutes.md` for incident-mode read/write routes, disabled-action metadata, support/admin routes, and audit routes touched or confirmed.
- [ ] Run targeted incident-mode tests, emergency-disable tests, support/admin permission tests, stable-copy tests, and provider-redaction tests only.

## Batch 18 - Operational Analytics And Management Signals

- [ ] Add route-backed Command Center analytics for work aging, owner workload, queue throughput, SLA misses, blocker recurrence, source-system health, repeat exception customers, repeat exception carriers, repeat exception lanes, and failed action trends.
- [ ] Analytics must be role-redacted and should not expose margin, cost, carrier-private, customer-private, provider, or audit-only data to unauthorized users.
- [ ] Surface analytics as compact management strips, inspector context, manager views, or exportable summaries without turning the Command Center into a marketing dashboard.
- [ ] Define time windows, timezone behavior, aggregation limits, pagination/export caps, empty states, degraded states, and data freshness labels.
- [ ] Ensure analytics match the same source-of-truth rules used by queue rows, Dashboard summaries, Search results, and exports.
- [ ] Update `apiroutes.md` for analytics routes, export routes, filters, time-window parameters, redaction notes, and freshness metadata touched or confirmed.
- [ ] Run targeted analytics tests, timezone tests, redaction tests, aggregation consistency checks, export cap checks, and empty/degraded state checks only.

## Batch 19 - Runbooks And Support Recovery

- [ ] Add or update Command Center runbooks for wrong queue counts, missing work items, duplicate work items, stuck assignments, stuck bulk reviews, failed handoffs, failed exports, stale search/dashboard counts, and permission/redaction disputes.
- [ ] Support recovery workflows must identify what support can safely inspect, what requires admin permission, what requires engineering, and what must be handled through compensating action.
- [ ] Define recovery steps for replaying failed handoffs, reconciling Dashboard/Search/Command Center drift, correcting owner/state mistakes, and reopening incorrectly resolved work where allowed.
- [ ] Link support details from the UI only through collapsed, permissioned sections with operator-safe copy and no raw route/debug/provider payloads.
- [ ] Add audit evidence requirements for support diagnostics viewed, recovery attempted, recovery completed, recovery denied, and escalation to engineering.
- [ ] Update `apiroutes.md` for support diagnostic routes, recovery routes, audit routes, and browser support links touched or confirmed.
- [ ] Run targeted runbook source checks, support permission tests, recovery workflow tests, audit tests, and no-raw-diagnostic-copy checks only.

## Batch 20 - Production Monitoring And Alerting

- [ ] Define and implement monitoring signals for Command Center route latency, aggregation failures, failed mutations, failed exports, failed saved-view operations, permission-denial spikes, degraded source systems, notification failures, and incident-mode state.
- [ ] Establish route latency budgets and safe alert labels for `GET /api/operations/command-center`, selected-item hydration routes, mutation routes, export routes, saved-view routes, and cross-surface Dashboard/Search routes.
- [ ] Monitoring payloads must redact tenant data, customer data, carrier data, provider payloads, credentials, tokens, SQL, stack traces, and restricted financial values.
- [ ] Add support/admin observability views only if permissioned and route-backed; otherwise document external monitoring ownership without exposing internals in normal UI.
- [ ] Alerts must include owner, severity, route family, failure class, first seen, last seen, count, safe remediation link, and runbook link where available.
- [ ] Update `apiroutes.md` for monitoring/observability routes, alert routes, runbook links, and redaction notes touched or confirmed.
- [ ] Run targeted monitoring tests, alert-shape tests, redaction tests, route-latency budget source checks, and no-secret-observability checks only.

## Batch 21 - Manual QA And Visual Acceptance Matrix

- [ ] Create a manual QA matrix for desktop, laptop, tablet, narrow viewport, high zoom, keyboard-only, reduced motion, screen reader, and high-contrast scenarios.
- [ ] Cover empty, loading, full, high-volume, degraded, denied, stale, conflict, incident-mode, export, bulk-action, notification, and support/admin states.
- [ ] Include long customer names, long carrier names, long load numbers, long route names, long blocker text, many filters, many saved views, and many selected rows to catch overlap.
- [ ] Verify rail collapse/expand, top search, New Load, Command Center queue tabs, table, filters, inspector, modals, action menus, support details, and export/download controls.
- [ ] Record acceptance evidence in docs or targeted source checks without adding broad build, compile, deploy, commit, or git push requirements.
- [ ] Update `apiroutes.md` only for routes touched while adding QA support or smoke fixtures.
- [ ] Run targeted manual-QA source checks, visual contract checks, accessibility checks, no-overlap checks, and route-doc checks only.

## Batch 22 - Cutover, Legacy Cleanup, And Final Freeze Governance

- [ ] Remove or intentionally preserve legacy readiness panels, starter-only labels, feature-library card behavior, disabled preview actions, and stale route-copy based on the Batch 1 navigation model.
- [ ] Confirm normal operators cannot access internal Feature Library, admin diagnostics, provider internals, raw STLoads payloads, webhook internals, SQL, stack traces, or deployment/IBM/git wording through Command Center surfaces.
- [ ] Define cutover behavior for existing `/tms`, `/home`, `/operations`, `/dashboard`, `/search`, and direct enterprise routes during rollout and rollback.
- [ ] Add rollback notes for reverting the navigation model, disabling incident mode, disabling unsafe mutations, and restoring legacy shell behavior if production stability requires it.
- [ ] Define post-freeze exception categories and require classification for any future Command Center change: production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, visual-regression, accessibility, or live-stability.
- [ ] Update `apiroutes.md` with final cutover route inventory, legacy route status, rollback notes, and freeze exception route notes.
- [ ] Run targeted cutover checks, legacy-copy cleanup checks, normal-user access checks, route-doc drift checks, and final freeze governance checks only.

## Batch 23 - Retention, Legal Hold, And Audit Retention

- [ ] Define retention periods for Command Center work items, queue snapshots, action results, exports, saved views, alerts, notifications, comments, support diagnostics, incident records, monitoring events, and audit evidence.
- [ ] Implement or verify legal hold behavior so held work items, action evidence, exports, comments, diagnostics, and audit records cannot be purged while hold is active.
- [ ] Ensure export files, generated downloads, temporary artifacts, and support diagnostic snapshots have explicit expiration, purge, and access rules.
- [ ] Redact or purge restricted data according to retention policy without breaking immutable audit evidence needed for compliance.
- [ ] Add support/admin visibility into retention state only where permissioned and collapsed behind support details.
- [ ] Update `apiroutes.md` for retention, legal hold, export artifact, audit retention, and purge routes touched or confirmed.
- [ ] Run targeted retention tests, legal-hold tests, export-expiration tests, audit-immutability tests, redaction tests, and route-doc checks only.

## Batch 24 - Performance, Scale, And High-Volume Tenants

- [ ] Define scale targets for queue size, page size, cursor depth, filter combinations, selected-item hydration, saved views, exports, bulk actions, and analytics windows.
- [ ] Enforce pagination, cursoring, export caps, aggregation limits, timeout behavior, and rate limits without silently dropping work.
- [ ] Add high-volume tenant behavior for large queues, many owners, many saved views, many source modules, and slow source systems.
- [ ] Ensure frontend tables, filters, inspectors, bulk selection, and auto-refresh stay responsive without layout jumps or overlapping text.
- [ ] Backend queries must use safe indexed access patterns or documented query guards for source aggregation, filters, exports, analytics, and selected-item hydration.
- [ ] Update `apiroutes.md` for limits, cursors, export caps, rate limits, timeout behavior, and performance-related response metadata touched or confirmed.
- [ ] Run targeted pagination tests, high-volume source tests, export-cap tests, timeout/degraded tests, query-guard source checks, and no-overlap checks only.

## Batch 25 - API Contract Versioning And Compatibility

- [ ] Define versioning for Command Center list, queue item, module summary, selected hydration, related records, permitted actions, analytics, export, saved-view, incident-mode, notification, and monitoring response contracts.
- [ ] Add backward-compatibility rules for additive fields, removed fields, renamed enum values, deprecated actions, changed permission keys, and changed redaction behavior.
- [ ] Frontend must tolerate missing optional fields, unknown enum values, unsupported actions, deprecated routes, and degraded backend capabilities with stable operator-safe fallbacks.
- [ ] Backend must return explicit contract version or capability metadata where needed for the shell to choose supported behavior.
- [ ] Deprecation policy must require `apiroutes.md` updates, targeted compatibility tests, and migration notes before route or response changes ship.
- [ ] Update `apiroutes.md` for contract version fields, capability metadata, deprecation notes, and route compatibility requirements touched or confirmed.
- [ ] Run targeted contract compatibility tests, unknown-field tests, unknown-enum tests, deprecated-route tests, fallback UI tests, and route-doc checks only.

## Batch 26 - Data Migration, Backfill, And Reconciliation

- [ ] Define how existing Loads, Tasks, Tracking events, Load Board handoffs, Documents, EDI/Tenders, LTL Orders, billing blockers, customer follow-ups, and carrier follow-ups become Command Center work items.
- [ ] Add safe backfill behavior that preserves company scope, source ownership, dedupe keys, priority rules, timestamps, ownership, and audit evidence.
- [ ] Ensure rollout backfill cannot create duplicate work items, duplicate notifications, duplicate tasks, duplicate exports, or duplicate external-provider actions.
- [ ] Add reconciliation jobs or checks for Dashboard/Search/Command Center count drift, missing source records, stale resolved items, orphaned queue items, and duplicate source blockers.
- [ ] Provide support/admin review of reconciliation results without exposing raw SQL, provider payloads, cross-company data, or restricted financial details.
- [ ] Update `apiroutes.md` for backfill, reconciliation, drift-check, support review, and audit routes touched or confirmed.
- [ ] Run targeted migration/backfill source checks, dedupe tests, reconciliation tests, drift tests, tenant-boundary tests, and route-doc checks only.

## Batch 27 - Feature Flags, Rollout Control, And Kill Switches

- [ ] Add or verify feature flags for Command Center shell navigation, embedded panels, direct route handoff, role-specific views, work actions, bulk actions, exports, notifications, analytics, incident mode, and support diagnostics.
- [ ] Support internal-only preview, tenant-by-tenant enablement, user/role allowlists, staged rollout, emergency rollback, degraded-mode switch, and kill switches for risky mutations.
- [ ] Kill switches must fail closed for external-provider actions, STLoads pushes/retries, destructive actions, bulk actions, notification sends, and exports where appropriate.
- [ ] Rollout state must be visible to support/admin users with safe labels and hidden from normal operators except for stable unavailable/degraded copy.
- [ ] Feature flag decisions must be enforced in backend routes and reflected in frontend controls so disabled routes cannot be bypassed by direct calls.
- [ ] Update `apiroutes.md` for flag/capability metadata, rollout routes, kill-switch behavior, and disabled-route responses touched or confirmed.
- [ ] Run targeted feature-flag tests, rollout tests, kill-switch tests, direct-route bypass tests, permission tests, and route-doc checks only.

## Batch 28 - Training, Operator Readiness, And Change Management

- [ ] Create role-specific operator readiness material for dispatchers, managers, finance/billing users, tracking users, support/admin users, read-only users, and auditors.
- [ ] Document the daily workflow: start in queue lane, filter work, select row, inspect blockers, take permitted action, review audit/activity, export when allowed, and escalate when blocked.
- [ ] Document what changed from old Operations, old `/tms` readiness panels, and feature-library behavior so operators understand the new product flow.
- [ ] Add support troubleshooting guidance for permission denied, missing work, duplicate work, stale row, failed action, degraded source, failed export, and incident mode.
- [ ] Training content must avoid internal implementation copy, API paths, provider payloads, SQL, secrets, deployment wording, and debug language in normal operator-facing material.
- [ ] Update `apiroutes.md` only for any route-backed help, support, or guide links touched or confirmed.
- [ ] Run targeted training-doc source checks, no-internal-copy checks, support-guide checks, role-coverage checks, and route-doc checks only.

## Batch 29 - Data Ownership, Stewardship, And Correction Boundaries

- [ ] Define which source module owns every Command Center field: Loads, Tasks, Tracking, Load Boards, Documents, EDI/Tenders, LTL, Billing, Customers, Carriers, Locations, Finance, Support, or Audit.
- [ ] Command Center must display and act on work without becoming the unauthorized source of truth for source-owned fields.
- [ ] Define which fields can be corrected from Command Center, which require source-route correction, which require support/admin permission, and which require compensating action.
- [ ] Add ownership and correction guidance to the inspector for blocked records, stale data, duplicate records, permission-denied corrections, and source-system discrepancies.
- [ ] Corrections must preserve audit evidence, company scope, optimistic concurrency, idempotency where retryable, and stable redacted errors.
- [ ] Update `apiroutes.md` for correction routes, source-route links, ownership metadata, compensation routes, and audit routes touched or confirmed.
- [ ] Run targeted ownership tests, source-of-truth tests, correction-permission tests, compensating-action tests, audit tests, and route-doc checks only.

## Batch 30 - Privacy, Sensitive Notes, And Customer-Safe Boundaries

- [ ] Define privacy rules for internal comments, support notes, customer-safe notes, carrier-private notes, finance notes, compliance notes, provider diagnostics, and audit-only notes.
- [ ] Ensure comments and notes are classified at creation time and rendered only where the authenticated role and route permission allow them.
- [ ] Exports, notifications, alerts, analytics, and support diagnostics must mask or omit sensitive notes according to their classification.
- [ ] Add safe copy for redacted comments, hidden notes, denied comments, unavailable note routes, and deleted/purged notes.
- [ ] Prevent internal notes from leaking through Search, Dashboard, Command Center summaries, related records, exports, notifications, browser titles, logs, or error envelopes.
- [ ] Update `apiroutes.md` for notes/comment routes, redaction metadata, export masking behavior, notification masking behavior, and audit routes touched or confirmed.
- [ ] Run targeted sensitive-note tests, redaction tests, export masking tests, notification masking tests, Search/Dashboard leakage checks, and route-doc checks only.

## Batch 31 - Disaster Recovery And Read-Only Fallback

- [ ] Define disaster recovery behavior when Command Center aggregation, selected-item hydration, saved views, exports, notifications, analytics, incident mode, or source systems are unavailable.
- [ ] Provide safe read-only fallback states that let operators continue through source routes where permitted without pretending Command Center data is current.
- [ ] Add source-route fallback links for Loads, Tasks, Tracking, Load Boards, Documents, EDI/Tenders, LTL Orders, Dashboard, and Search only when permissions allow them.
- [ ] Recovery after partial outage must reconcile stale queue items, pending mutations, duplicate notifications, failed exports, unresolved incidents, and selected-row state.
- [ ] Operator copy must explain unavailable, degraded, read-only, and recovery states without provider payloads, stack traces, SQL, or internal route/debug language.
- [ ] Update `apiroutes.md` for fallback routes, degraded/read-only response metadata, recovery routes, and incident/reconciliation routes touched or confirmed.
- [ ] Run targeted disaster-recovery tests, read-only fallback tests, source-route permission tests, partial-outage reconciliation tests, and stable-copy checks only.

## Batch 32 - Post-Freeze Change Intake And Governance

- [ ] Define the post-freeze intake process for future Command Center changes, including required classification, owner, route impact, permission impact, data impact, test impact, rollback plan, and support impact.
- [ ] Require any post-freeze change to classify as production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, visual-regression, accessibility, performance, privacy, legal-hold, or live-stability.
- [ ] Require `apiroutes.md` updates for every touched, added, changed, removed, or confirmed browser/API route before the change can be accepted.
- [ ] Require targeted checks only for the changed surface and prohibit broad builds/compiles/deploys unless explicitly approved for that change.
- [ ] Add a lightweight final-review checklist for future agents: inspect worktree, preserve unrelated changes, implement one batch/change only, update route docs, run targeted checks, remove completed batch/change item, and report risks.
- [ ] Update `apiroutes.md` only if route-backed governance/help surfaces are touched or confirmed.
- [ ] Run targeted governance-doc checks, route-doc consistency checks, no-broad-command policy checks, and freeze-exception checklist checks only.
