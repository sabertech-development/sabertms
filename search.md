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

### 11. Add Search Alerts

**Files:**
- Create: `backend/migrations/0007_search_alerts.sql`
- Create: `backend/src/api/search_alerts.rs`
- Modify: `backend/src/api/mod.rs`
- Modify: `frontend/src/pages/search.rs`

- [ ] Create `search_alerts` table with `id`, `user_id`, `name`, `query`, `scope`, `filters`, `enabled`, `last_checked_at`, `created_at`, `updated_at`.
- [ ] Add `GET /api/search/alerts`.
- [ ] Add `POST /api/search/alerts`.
- [ ] Add `PUT /api/search/alerts/:id`.
- [ ] Add `DELETE /api/search/alerts/:id`.
- [ ] Add `POST /api/search/alerts/:id/test`.
- [ ] Add tests for alert ownership and validation.
- [ ] Add a frontend alerts panel that slides completely in and out to the right.
- [ ] Add enable/disable controls.

**Acceptance Criteria:**
- Operators can define repeatable search alerts.
- Alerts are hidden unless the operator opens the panel.
- Alert APIs are authenticated and ownership-safe.

---

### 12. Add Search Audit Logging

**Files:**
- Create: `backend/migrations/0008_search_audit.sql`
- Create: `backend/src/search/audit.rs`
- Modify: `backend/src/api/search.rs`

- [ ] Create `search_audit_log` table with `id`, `user_id`, `query`, `scope`, `filters`, `result_count`, `duration_ms`, `created_at`.
- [ ] Log every successful search.
- [ ] Log rejected searches with `result_count=0`.
- [ ] Do not log raw credentials, session tokens, or secrets.
- [ ] Add tests proving audit rows are written for successful searches.
- [ ] Add tests proving rejected unauthorized searches do not leak result data.

**Acceptance Criteria:**
- Search activity can be reviewed for compliance and troubleshooting.
- Audit logging does not expose sensitive secrets.

---

### 13. Add Rate Limiting And Abuse Protection

**Files:**
- Create: `backend/src/middleware/rate_limit.rs`
- Modify: `backend/src/main.rs`
- Modify: `backend/src/api/search.rs`

- [ ] Add per-user search rate limiting.
- [ ] Add per-IP fallback rate limiting for unauthenticated requests.
- [ ] Allow short bursts for top command search.
- [ ] Return `429` with `{"error":"rate_limited"}` when limits are exceeded.
- [ ] Add tests for per-user limits.
- [ ] Add tests for per-IP limits.
- [ ] Add frontend handling for `429` with `Search temporarily limited`.

**Acceptance Criteria:**
- Top command search remains usable.
- Broken clients cannot hammer the database indefinitely.

---

### 14. Add Loadboard Search Integration

**Files:**
- Modify: `apiroutes.md`
- Create: `backend/src/loadboard/client.rs`
- Modify: `backend/src/search/providers.rs`
- Modify: `backend/src/api/search.rs`

- [ ] Document the loadboard search route in `apiroutes.md`.
- [ ] Add `LOADBOARD_BASE_URL` config with default `https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud`.
- [ ] Add `LoadboardClient`.
- [ ] Add `GET /api/loadboard/search?q=...` proxy route if the loadboard exposes a search API.
- [ ] If the loadboard does not expose search yet, add a required route entry: `GET /api/search` on STLoads returning posted load records.
- [ ] Merge loadboard results into Saber search when scope is `all` or `loadboard`.
- [ ] Mark remote results with `result_type=loadboard_post`.
- [ ] Add timeout handling so remote loadboard search cannot stall Saber search.
- [ ] Add tests using a mocked HTTP client.

**Acceptance Criteria:**
- Saber search can surface loadboard records.
- Loadboard failures degrade gracefully instead of breaking local search.

---

### 15. Add Result Detail APIs

**Files:**
- Create: `backend/src/api/customers.rs`
- Create: `backend/src/api/carriers.rs`
- Create: `backend/src/api/locations.rs`
- Create: `backend/src/api/contacts.rs`
- Modify: `backend/src/api/mod.rs`
- Modify: `frontend/src/pages/customers.rs`
- Modify: `frontend/src/pages/carriers.rs`
- Modify: `frontend/src/pages/locations.rs`
- Modify: `frontend/src/pages/contact_log.rs`

- [ ] Add `GET /api/customers/:id`.
- [ ] Add `GET /api/carriers/:id`.
- [ ] Add `GET /api/locations/:id`.
- [ ] Add `GET /api/contacts/:id`.
- [ ] Return `404` with `{"error":"not_found"}` for missing records.
- [ ] Add tests for each detail API.
- [ ] Bind each Leptos detail page to its API.
- [ ] Show compact loading, error, and not-found states.

**Acceptance Criteria:**
- Search result detail routes display real database records.
- Search never sends the operator to a decorative placeholder page.

---

### 16. Add Search Result Highlighting

**Files:**
- Modify: `backend/src/search/query.rs`
- Modify: `backend/src/search/providers.rs`
- Modify: `frontend/src/pages/search.rs`
- Modify: `frontend/styles.css`

- [ ] Add `matched_fields` to every result.
- [ ] Include field labels such as `Load Number`, `Customer`, `Email`, `MC`, `City`, `Message Body`.
- [ ] Add short matched snippets for long text fields.
- [ ] Highlight matched terms in the result row title and inspector summary.
- [ ] Escape rendered highlight content so user input cannot inject HTML.
- [ ] Add frontend tests or compile-time checks for highlight rendering helpers.

**Acceptance Criteria:**
- Operators can see why a result matched.
- Highlighting is safe against injected markup.

---

### 17. Add Observability

**Files:**
- Modify: `backend/src/api/search.rs`
- Modify: `backend/src/search/providers.rs`
- Modify: `backend/src/main.rs`

- [ ] Add tracing spans for search request, provider execution, database query, and response assembly.
- [ ] Record duration per provider.
- [ ] Record total result count.
- [ ] Record scope and filter names without logging sensitive raw values.
- [ ] Add structured error logs for database failures.

**Acceptance Criteria:**
- Slow searches can be diagnosed from logs.
- Logs are useful without leaking protected data.

---

### 18. Add Frontend Accessibility And Usability Pass

**Files:**
- Modify: `frontend/src/pages/search.rs`
- Modify: `frontend/src/app.rs`
- Modify: `frontend/styles.css`

- [ ] Add `aria-label` to the search form.
- [ ] Add `aria-live="polite"` to result count updates.
- [ ] Ensure active result row is keyboard-focusable.
- [ ] Ensure collapsed panels expose accurate `aria-expanded`.
- [ ] Ensure color contrast passes on dark backgrounds.
- [ ] Ensure focus outlines are visible.
- [ ] Verify the search page at desktop, tablet, and mobile widths.

**Acceptance Criteria:**
- Keyboard users can operate the search page.
- Screen readers get meaningful state updates.
- Dark styling remains readable.

---

### 19. Add End-To-End Verification

**Files:**
- Create: `frontend/tests/search.spec.ts` if Playwright is added.
- Or create: `docs/search-verification.md` if browser automation is not available.

- [ ] Verify unauthenticated users are redirected to login.
- [ ] Verify an authenticated user can search loads.
- [ ] Verify an authenticated user can search customers.
- [ ] Verify an authenticated user can search carriers.
- [ ] Verify an authenticated user can search locations.
- [ ] Verify an authenticated user can search contacts.
- [ ] Verify scope tabs update the URL.
- [ ] Verify saved views can be created, applied, renamed, and deleted.
- [ ] Verify alerts can be created, enabled, disabled, tested, and deleted.
- [ ] Verify top command search opens a selected result.
- [ ] Verify keyboard navigation works.

**Acceptance Criteria:**
- The search section has a repeatable operator workflow test.
- Regressions can be caught before pushing to Code Engine.

---

### 20. Add Deployment Readiness Checks

**Files:**
- Modify: `.env.example`
- Modify: `README.md`
- Modify: `apiroutes.md`

- [ ] Document `DATABASE_URL`.
- [ ] Document `DATABASE_SCHEMA`.
- [ ] Document `RUN_MIGRATIONS`.
- [ ] Document `LOADBOARD_BASE_URL`.
- [ ] Document search API routes.
- [ ] Document search permissions.
- [ ] Document migration order.
- [ ] Run `cargo fmt`.
- [ ] Run `cargo test --workspace`.
- [ ] Run `cargo check --workspace`.
- [ ] Run `trunk build --config Trunk.toml` from `frontend`.
- [ ] Confirm Code Engine secret contains all required environment variables.

**Acceptance Criteria:**
- Search can be built, tested, and deployed without relying on memory.
- Required production environment variables are documented.

---

## Required API Routes

1. `GET /api/search`
2. `GET /api/search/views`
3. `POST /api/search/views`
4. `PUT /api/search/views/:id`
5. `DELETE /api/search/views/:id`
6. `GET /api/search/alerts`
7. `POST /api/search/alerts`
8. `PUT /api/search/alerts/:id`
9. `DELETE /api/search/alerts/:id`
10. `POST /api/search/alerts/:id/test`
11. `GET /api/customers/:id`
12. `GET /api/carriers/:id`
13. `GET /api/locations/:id`
14. `GET /api/contacts/:id`
15. `GET /api/loadboard/search`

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
