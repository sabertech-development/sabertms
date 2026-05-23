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

1. Complete a search accessibility pass.
    - Verify focus order, labels, contrast, Escape behavior, keyboard traps, and screen-reader names for icon buttons.
    - Ensure sliding panels return focus to the launching control when closed.
    - Make filter chips, result rows, and inspector actions keyboard-operable.
    - Fix any text clipping or low-contrast states found during the pass.

2. Add search API contract versioning.
    - Define a stable versioned search response contract for result type, source, metadata, actions, pagination, and errors.
    - Keep frontend rendering resilient when new result providers are added.
    - Document the contract in `apiroutes.md`.
    - Add tests that protect the response shape from accidental breaking changes.

3. Add isolated backend provider tests.
    - Test each search provider independently: loads, load events, customers, carriers, locations, contacts, documents, messages, invoices, tasks, loadboard, and STLoads.
    - Verify scope filtering, permissions, normalization, pagination, and empty results per provider.
    - Keep provider fixtures minimal and realistic.
    - Ensure failures identify the provider that regressed.

4. Add query performance guards.
    - Enforce max limits, bounded offsets or cursors, indexed predicates, and query timeout boundaries.
    - Add safeguards for broad empty-query searches and expensive wildcard patterns.
    - Capture slow query telemetry for admin review.
    - Add backend tests for limit enforcement and timeout behavior where practical.

5. Add remote STLoads resilience.
    - Handle STLoads timeout, unavailable, malformed response, and partial result scenarios.
    - Return local Saber TMS results even when the remote loadboard search fails.
    - Surface remote failure status in the UI without blocking local search.
    - Add retry/backoff or short-lived cache behavior where appropriate.

6. Add tenant and company isolation tests.
    - Prove one company cannot see another company's search results, saved views, alerts, exports, recent searches, or telemetry.
    - Include direct backend route tests, not only UI checks.
    - Cover both normal users and admin-like roles.
    - Treat failed isolation tests as release blockers.

7. Standardize search audit events.
    - Emit consistent audit events for search, export, open result, alert test, saved view create/update/delete, recent search reuse, and loadboard push.
    - Include actor, company, route, result type, record ID when applicable, source, success/failure, and correlation ID.
    - Avoid logging sensitive query payloads beyond what is operationally necessary.
    - Update `apiroutes.md` if audit behavior affects route documentation.

8. Add rate limit tiers for search operations.
    - Define separate limits for normal search, export, alert testing, saved view mutation, and remote STLoads calls.
    - Return clear rate-limit responses that the frontend can render without breaking search state.
    - Include per-user and per-company protection where needed.
    - Add backend tests for tier boundaries.

9. Add request correlation IDs.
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
27. `POST /api/loadboard/stloads/push`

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
