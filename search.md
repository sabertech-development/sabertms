# Search Section Completion Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** Complete Saber TMS search so operators can reliably find, filter, open, and act on loads, events, customers, carriers, locations, contacts, documents, messages, invoices, tasks, and loadboard records.

**Architecture:** Keep the search API behind authenticated Axum routes, backed by PostgreSQL search indexes and typed result models. Keep Leptos responsible for query state, keyboard navigation, result inspection, saved views, and detail navigation. Middleware should enforce auth, audit searches, rate-limit abusive usage, and prevent data leakage between scopes.

**Tech Stack:** Rust, Axum, SQLx, PostgreSQL, Leptos, Leptos Router, gloo-net, serde, Code Engine.

---

## Current Baseline

- Backend route exists: `GET /api/search?q=...&scope=...`
- Backend currently indexes loads, load events, customers, carriers, locations, and contacts.
- Frontend page exists: `/search`
- Top command search exists in `frontend/src/app.rs`.
- Detail routes exist for loads, customers, carriers, locations, and contact log records.
- Migration exists for network records: `backend/migrations/0003_network_core.sql`

---

## Numbered Completion Tasks

1. Add an active filter summary row.
    - Show active filters as removable compact chips above the result list.
    - Include query, scope, status, date range, source, sort, and remote STLoads inclusion when active.
    - Allow one-click removal of individual filters without resetting the whole search.
    - Keep keyboard navigation and URL query state in sync.

2. Add match reason display.
    - Show a concise reason for each result, such as matched load number, carrier MC, customer name, email, phone, city/state, document title, or invoice number.
    - Include match reason in the inspector when a result is selected.
    - Extend backend result metadata only where needed and update `apiroutes.md` if the API contract changes.
    - Add tests for match reason generation on important result types.

3. Add dense and comfortable result views.
    - Provide a compact toggle for dense and comfortable result spacing.
    - Persist the selected density per user.
    - Ensure tables, inspector rows, and result cards remain aligned and readable at both densities.
    - Avoid layout shifts when switching density.

4. Add sticky selected-result actions.
    - Keep primary actions visible when a result is selected, including open, copy ID, create task, export, and push to loadboard when permitted.
    - Hide unavailable actions based on result type and permissions.
    - Audit server-backed actions where required.
    - Preserve inspector collapse/expand behavior.

5. Refine search loading states.
    - Replace disruptive loading indicators with subtle progress bars or skeleton rows.
    - Distinguish initial load, query refresh, pagination load, saved view load, alert test, and remote STLoads fetch states.
    - Prevent duplicate submissions while still allowing cancellation or query replacement.
    - Keep the interface usable during long-running searches.

6. Add tablet and narrow viewport search layout.
    - Ensure search, filters, results, side panels, and inspector stack cleanly on narrow widths.
    - Make saved views, alerts, and inspector slide panels usable on tablet-sized screens.
    - Verify no text overlaps, clipped buttons, or inaccessible controls.
    - Keep the desktop dispatch layout unchanged except where responsive constraints require cleanup.

7. Add contextual keyboard help.
    - Expose keyboard shortcuts only when search is focused or through a compact help action.
    - Include existing shortcuts for focus search, result navigation, open selected result, close panels, and clear selection.
    - Keep shortcut help out of the main operator workflow.
    - Ensure shortcuts do not conflict with form typing or browser defaults.

8. Add frontend error boundaries per search panel.
    - Ensure search results, inspector, saved views, and alerts fail independently.
    - Show compact recovery actions for retry, close panel, or clear state where appropriate.
    - Prevent one failed panel request from blanking the whole search screen.
    - Add frontend tests or component checks for recoverable panel failures where practical.

9. Add unsaved saved-view state.
    - Detect when an operator changes filters, sort, scope, or query after applying a saved view.
    - Show a subtle dirty state without interrupting search work.
    - Provide clear save, save as new, and discard paths.
    - Keep URL query state and saved view state consistent.

10. Add permission-aware search UI states.
    - Hide or disable row, inspector, export, alert, saved view, task, and loadboard actions based on permissions.
    - Keep disabled states visually consistent and accessible.
    - Ensure permission changes are enforced by backend routes, not only the frontend.
    - Add tests for important permission combinations.

11. Complete a search accessibility pass.
    - Verify focus order, labels, contrast, Escape behavior, keyboard traps, and screen-reader names for icon buttons.
    - Ensure sliding panels return focus to the launching control when closed.
    - Make filter chips, result rows, and inspector actions keyboard-operable.
    - Fix any text clipping or low-contrast states found during the pass.

12. Add search API contract versioning.
    - Define a stable versioned search response contract for result type, source, metadata, actions, pagination, and errors.
    - Keep frontend rendering resilient when new result providers are added.
    - Document the contract in `apiroutes.md`.
    - Add tests that protect the response shape from accidental breaking changes.

13. Add isolated backend provider tests.
    - Test each search provider independently: loads, load events, customers, carriers, locations, contacts, documents, messages, invoices, tasks, loadboard, and STLoads.
    - Verify scope filtering, permissions, normalization, pagination, and empty results per provider.
    - Keep provider fixtures minimal and realistic.
    - Ensure failures identify the provider that regressed.

14. Add query performance guards.
    - Enforce max limits, bounded offsets or cursors, indexed predicates, and query timeout boundaries.
    - Add safeguards for broad empty-query searches and expensive wildcard patterns.
    - Capture slow query telemetry for admin review.
    - Add backend tests for limit enforcement and timeout behavior where practical.

15. Add remote STLoads resilience.
    - Handle STLoads timeout, unavailable, malformed response, and partial result scenarios.
    - Return local Saber TMS results even when the remote loadboard search fails.
    - Surface remote failure status in the UI without blocking local search.
    - Add retry/backoff or short-lived cache behavior where appropriate.

16. Add tenant and company isolation tests.
    - Prove one company cannot see another company's search results, saved views, alerts, exports, recent searches, or telemetry.
    - Include direct backend route tests, not only UI checks.
    - Cover both normal users and admin-like roles.
    - Treat failed isolation tests as release blockers.

17. Standardize search audit events.
    - Emit consistent audit events for search, export, open result, alert test, saved view create/update/delete, recent search reuse, and loadboard push.
    - Include actor, company, route, result type, record ID when applicable, source, success/failure, and correlation ID.
    - Avoid logging sensitive query payloads beyond what is operationally necessary.
    - Update `apiroutes.md` if audit behavior affects route documentation.

18. Add rate limit tiers for search operations.
    - Define separate limits for normal search, export, alert testing, saved view mutation, and remote STLoads calls.
    - Return clear rate-limit responses that the frontend can render without breaking search state.
    - Include per-user and per-company protection where needed.
    - Add backend tests for tier boundaries.

19. Add request correlation IDs.
    - Attach a correlation ID to frontend search requests, Axum logs, audit events, and remote STLoads calls.
    - Return the correlation ID in error responses for support/debugging.
    - Ensure logs can connect a frontend action to backend provider activity.
    - Document correlation behavior in `apiroutes.md`.

## Required API Routes

1. `GET /api/search`
2. `GET /api/search/export`
3. `GET /api/search/views`
4. `POST /api/search/views`
5. `PUT /api/search/views/:id`
6. `DELETE /api/search/views/:id`
7. `GET /api/search/alerts`
8. `POST /api/search/alerts`
9. `PUT /api/search/alerts/:id`
10. `DELETE /api/search/alerts/:id`
11. `POST /api/search/alerts/:id/test`
12. `GET /api/customers/:id`
13. `GET /api/carriers/:id`
14. `GET /api/locations/:id`
15. `GET /api/contacts/:id`
16. `GET /api/documents/:id`
17. `GET /api/messages/:id`
18. `GET /api/tasks/:id`
19. `GET /api/accounting/invoices/:id`
20. `GET /api/loadboard/loads/:id`
21. `GET /api/search/quality`
22. `GET /api/search/recent`
23. `GET /api/search/recent/:id`
24. `POST /api/search/recent`
25. `DELETE /api/search/recent/:id`
26. `GET /api/loadboard/search`

---

## Required Frontend Routes

1. `/search`
2. `/loads/:load_id`
3. `/customers/:customer_id`
4. `/carriers/:carrier_id`
5. `/locations/:location_id`
6. `/contact-log/:contact_id`
7. `/documents/:document_id`
8. `/messages/:message_id`
9. `/tasks/:task_id`
10. `/accounting/invoices/:invoice_id`
11. `/load-boards/:post_id`

---

## Final Verification Commands

Run these from the repository root unless noted:

```powershell
cargo fmt
cargo test --workspace
cargo check --workspace
```

Run this from `frontend`:

```powershell
trunk build --config Trunk.toml
```

Expected result:

- All tests pass.
- Workspace check exits with code `0`.
- Trunk build exits with code `0`.
- No deployment is performed until explicitly requested.
