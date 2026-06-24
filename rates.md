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

### Task 33 - Remove Production-Visible Scaffold And QA Badges

- Remove production-visible scaffold/status copy from `/rates`, including viewport, keyboard, raw-copy, route-safe, route-backed, and internal readiness badges.
- Keep QA/readiness evidence available only in docs, targeted checks, or permission-gated support diagnostics.
- Ensure normal users do not see route internals, testing labels, or implementation-proof copy.

Routes:
- Browser: `/rates`
- API: no new API route required.

Targeted checks:
- Production `/rates` UI has no visible scaffold, route-safety, raw-copy, or QA badge language.
- Support diagnostics remain permission-gated and collapsed.

### Task 34 - Simplify Rates KPI Summary

- Replace the oversized metric tile grid with a compact operational KPI row.
- Keep only user-actionable KPIs: Active, Pending Approval, Expiring Soon, Conflicts, Missing Evidence, and Import Review.
- Remove Source, Redaction, route, and implementation metadata from visible KPI cards.
- Ensure KPI cards are compact, scan-friendly, and do not force the table below the first useful viewport.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates/summary`

Targeted checks:
- KPI row fits cleanly at desktop, laptop, narrow, and mobile-adjacent widths.
- No KPI exposes API route text or internal readiness metadata.

### Task 35 - Consolidate Rates Tabs Into Workflow Groups

- Reduce visible tabs to Active, Pending, Expiring, Drafts, Import Review, and Issues.
- Move Conflicts, Missing Evidence, Legal Hold, and Data Quality into the Issues workflow grouping.
- Preserve existing route-backed filtering and saved-view behavior.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`

Targeted checks:
- Tabs remain keyboard reachable, preserve selected state, and map to route-backed filters.
- Duplicate or overlapping tab labels are removed.

### Task 36 - Collapse Advanced Filters And Prioritize Search

- Keep primary search and the most common filters visible.
- Move advanced filters into a collapsible panel or drawer.
- Show active filters as compact removable chips.
- Preserve saved views, Apply, Clear, Save View, and Reset View workflows without consuming excessive vertical space.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`
- API: `GET /api/finance/rates/saved-views`
- API: `POST /api/finance/rates/saved-views`

Targeted checks:
- Default filter area is compact.
- Advanced filters are keyboard accessible and retain route-backed query behavior.

### Task 37 - Redesign Rates Empty And No-Selection States

- Replace blank table/inspector states with useful empty states.
- When no rows match, show clear copy plus actions for New Rate, Import Rates, and Clear Filters where permissions allow.
- When no rate is selected, hide or soften the inspector instead of showing large tables of dash values.
- Do not show fake rows or demo data.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`

Targeted checks:
- Empty, no-results, denied, failed, degraded, and support-denied states are useful and route-safe.
- No-selection inspector does not dominate the page.

### Task 38 - Make The Rates Table The Primary Surface

- Rebalance layout so the rate table becomes the main first-viewport workspace.
- Reduce vertical padding and large bordered panels around header, summary, tabs, and filters.
- Keep the table, selection, sorting, pagination, and inspector relationship clear.
- Prevent page-wide scroll caused by oversized summary/filter chrome.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`

Targeted checks:
- Table appears within the first useful viewport on desktop and laptop widths.
- Large-list UI remains stable without layout collapse.

### Task 39 - Tighten Inspector Layout And Selection Behavior

- Make the inspector compact when no rate is selected.
- When a rate is selected, show the highest-value sections first: Summary, Parties, Lane, Pricing, Status, Evidence, Activity.
- Collapse lower-frequency support/governance details behind permission-gated sections.
- Remove repeated dash rows and empty cards.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates/:rate_id`
- API: `GET /api/finance/rates/:rate_id/activity`
- API: `GET /api/finance/rates/:rate_id/documents`

Targeted checks:
- Inspector does not waste space in no-selection state.
- Restricted financial fields remain redacted without `finance.rates.margin`.

### Task 40 - Move Route And Diagnostic Language Out Of Normal UI

- Remove visible route/internal language such as API method/path text, route-safe, route-backed, raw-copy, and implementation diagnostics from normal `/rates` UI.
- Keep route and diagnostic details only in `apiroutes.md`, targeted checks, and permission-gated support diagnostics.
- Ensure normal operators see business labels instead of engineering labels.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates/:rate_id/diagnostics`
- API: `GET /api/finance/rates/observability`

Targeted checks:
- Non-support users never see raw route strings or internal implementation labels in `/rates`.
- Support diagnostics remain collapsed and permission-gated.

### Task 41 - Apply Production Visual Density And Spacing Pass

- Reduce oversized card padding, heavy borders, and repeated panel framing.
- Use consistent compact row heights, filter spacing, tab sizing, and inspector spacing.
- Keep contrast, focus states, and readable text intact.
- Avoid nested card-on-card layouts.

Routes:
- Browser: `/rates`

Targeted checks:
- Visual density improves without text overlap or inaccessible targets.
- Desktop, laptop, narrow, and mobile-adjacent layouts remain usable.

### Task 42 - Separate Enterprise Evidence From Operator Workflow

- Move enterprise readiness evidence, route documentation, security proof, and QA proof out of the normal operator workflow.
- Keep only actionable pricing workflow content visible by default.
- Preserve production evidence in docs, scripts, support diagnostics, and final freeze evidence.

Routes:
- Browser: `/rates`
- API: all `/api/finance/rates*` support/diagnostic routes already documented.

Targeted checks:
- Operator UI is business-workflow focused.
- Enterprise evidence remains discoverable through approved support/readiness paths.

### Task 43 - Establish Primary Action Hierarchy

- Define a clear action hierarchy for New Rate, Import Rates, Export, Save View, Refresh, and bulk actions.
- Keep primary actions visually distinct from secondary and destructive actions.
- Place actions consistently across the command bar, filter area, table toolbar, inspector, drawers, and empty states.
- Ensure disabled actions show safe, business-readable reasons.

Routes:
- Browser: `/rates`
- API: `POST /api/finance/rates`
- API: `POST /api/finance/rates/import`
- API: `GET /api/finance/rates/export`
- API: `POST /api/finance/rates/saved-views`
- API: `POST /api/finance/rates/bulk`

Targeted checks:
- Primary, secondary, destructive, disabled, and permission-restricted actions are visually and semantically distinct.
- Action placement is consistent across normal, empty, selected, and bulk-selection states.

### Task 44 - Polish Table Row Interaction States

- Add polished row states for hover, selected, keyboard focus, disabled, stale, conflict, legal-hold, approval-blocked, missing-evidence, and restricted rows.
- Preserve table semantics and keyboard row selection.
- Ensure state styling does not rely on color alone.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`

Targeted checks:
- Row state is visible, accessible, and stable while navigating by mouse and keyboard.
- Legal-hold, conflict, stale, and approval-blocked rows show safe business labels.

### Task 45 - Add Bulk Selection And Review UX

- Add checkbox selection, select-all-on-page, clear selection, and selected-count feedback.
- Add a bulk action review bar or drawer with eligible, skipped, blocked, restricted, high-risk, and approval-required counts.
- Require review confirmation before bulk renew, expire, replace, owner assignment, archive/retention review, or other governed bulk actions.

Routes:
- Browser: `/rates`
- API: `POST /api/finance/rates/bulk`

Targeted checks:
- Bulk selection is keyboard accessible and preserves tenant/permission constraints.
- Bulk review clearly explains skipped, blocked, restricted, and approval-required records before mutation.

### Task 46 - Improve Column Management UX

- Add visible column management for show, hide, reorder, reset, and saved-view persistence.
- Keep essential columns pinned or protected where needed.
- Prevent horizontal layout chaos by defining responsive priority and overflow behavior.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates/saved-views`
- API: `POST /api/finance/rates/saved-views`
- API: `PATCH /api/finance/rates/saved-views/:view_id`

Targeted checks:
- Column choices persist per saved view.
- Column controls are keyboard accessible and do not expose restricted fields without permission.

### Task 47 - Improve Sort, Count, And Pagination UX

- Make active sort state visible in table headers.
- Add cursor/page controls and route-backed result count context.
- Show current range, applied filters, and empty/export-empty behavior without raw API copy.
- Preserve stable layout while loading next/previous result pages.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`

Targeted checks:
- Sort state is visually obvious and screen-reader understandable.
- Pagination and count context remain route-backed and operator-safe.

### Task 48 - Move Import Review Into A Focused Drawer

- Move import validation, accepted/rejected/warning row summaries, duplicate/overlap review, rejected rows, and apply controls into a focused Import Review drawer or panel.
- Keep import review separate from normal filters.
- Provide clear actions for Validate, Download Rejected Rows, Apply Import, Review Duplicates, and Review Conflicts.

Routes:
- Browser: `/rates`
- API: `POST /api/finance/rates/import/validate`
- API: `POST /api/finance/rates/import`
- API: `GET /api/finance/rates/imports/:import_id`
- API: `GET /api/finance/rates/imports/:import_id/rejected-rows`

Targeted checks:
- Import Review does not visually blend into filters.
- Bad rows, warnings, duplicates, conflicts, and approval-required rows remain clear before apply.

### Task 49 - Polish New Rate Drawer And Validation Flow

- Convert New Rate creation into a guided drawer or modal with Save Draft, Submit Approval, and Cancel flows.
- Add inline validation, duplicate/conflict preview, evidence prompts, effective-date checks, and pricing preview.
- Preserve draft state and safe recovery if the drawer closes unexpectedly.

Routes:
- Browser: `/rates`
- API: `POST /api/finance/rates`
- API: `POST /api/finance/rates/validate`
- API: `POST /api/finance/rates/conflicts`

Targeted checks:
- New Rate flow is keyboard accessible, validates inline, and does not create fake rows.
- Duplicate/conflict and evidence-required states are shown before submit.

### Task 50 - Define Responsive Sidebar And Inspector Behavior

- Define exact behavior for the left navigation, table, filters, drawers, and inspector at desktop, laptop, narrow, and mobile-adjacent widths.
- Collapse the inspector to a drawer on tight widths.
- Avoid double-scroll traps between the page, table, sidebar, and inspector.
- Preserve focus and selected row context when the inspector opens or closes.

Routes:
- Browser: `/rates`

Targeted checks:
- Responsive layouts avoid overlap, double-scroll traps, and inaccessible offscreen controls.
- Focus returns correctly after closing drawers or inspector panels.

### Task 51 - Add Consistent Toasts And Inline Error Feedback

- Add consistent success, warning, and error feedback for save view, import validate/apply, approve/reject/request changes, update, export, bulk action, visibility update, diagnostics failure, and support-denied outcomes.
- Use route-safe, business-readable error copy.
- Keep inline field errors near the relevant control and use toasts for global workflow outcomes.

Routes:
- Browser: `/rates`
- API: all `/api/finance/rates*` mutation routes already documented.

Targeted checks:
- Success/error feedback is consistent, accessible, and does not expose stack traces, SQL, provider payloads, route internals, tokens, or credentials.

### Task 52 - Add Skeleton And Loading States

- Replace abrupt blank/loading copy with table skeletons, inspector skeletons, KPI skeletons, and drawer skeletons.
- Keep skeleton dimensions stable to prevent layout shift.
- Provide reduced-motion-safe loading behavior.

Routes:
- Browser: `/rates`
- API: `GET /api/finance/rates`
- API: `GET /api/finance/rates/:rate_id`
- API: `GET /api/finance/rates/summary`

Targeted checks:
- Loading states do not resize controls, overlap text, or hide keyboard focus.
- Reduced-motion users do not receive distracting animation.

### Task 53 - Improve Labels, Tooltips, And Information Scent

- Rename vague labels into business-readable terms, such as Pending, Issues, Evidence Needed, Expiring, and Import Review.
- Add concise tooltips for unfamiliar icons, status chips, disabled actions, approval states, conflict states, legal hold, and restricted values.
- Avoid long explanatory text inside the normal workflow.

Routes:
- Browser: `/rates`

Targeted checks:
- Labels are concise, business-readable, and consistent across tabs, KPIs, filters, table, inspector, and drawers.
- Tooltips are keyboard and screen-reader accessible.

### Task 54 - Complete Interaction Accessibility QA

- Verify tab order, escape behavior, focus restore after drawers/modals, keyboard row selection, screen-reader announcements for async updates, live regions for validation/toasts, and accessible names for icon buttons.
- Verify table navigation, bulk selection, import drawer, New Rate drawer, inspector drawer, saved views, and column management.
- Keep reduced-motion, high-contrast, and zoom behavior usable.

Routes:
- Browser: `/rates`

Targeted checks:
- Interaction accessibility QA covers normal, empty, loading, no-results, denied, degraded, failed, stale-version, conflict, approval-blocked, import-failed, export-empty, support-denied, kill-switch-disabled, and legal-hold-blocked states.

### Task 55 - Final Route Documentation And Production Freeze Evidence

- Record every browser/API route touched, added, changed, or confirmed in `apiroutes.md`.
- Record final evidence for UI, backend contracts, middleware, redaction, permissions, route docs, accessibility, database readiness, observability, imports/exports, rating engine, formula governance, consumer contracts, API versioning, event/outbox, approval workflow, retention/legal hold, kill switches, disaster recovery, and owner signoff.
- Do not mark production ready until required finance, operations, security, QA, database, support, and integration owner signoffs are recorded.

Routes:
- Browser: `/rates`
- API: all `/api/finance/rates*`, `/api/finance/rate-books*`, and documented consumer routes.

Targeted checks:
- Route documentation drift check passes.
- Rates freeze evidence check passes.
- `git diff --check` passes on touched files.
