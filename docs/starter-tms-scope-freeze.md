# Starter TMS Scope Freeze

Date: 2026-06-18
Owner: Starter TMS release owner
Status: frozen

## Freeze Decision

Starter TMS Build Load / New Load workflow scope is frozen after completion of Batches 01-08. This freeze covers the customer-safe `/tms` and `/home` shell, browser-local draft recovery, controlled validation, autocomplete, mileage estimate states, required-document checklist, production load-create handoff, entitlement gating, route-owned observability, responsive layout, accessibility behavior, and support-safe diagnostics.

The broader Starter product shell remains outside this Build Load workflow freeze where later tasks explicitly cover customer-safe load summaries, limited status lifecycle, settings, team/user management, help/support, plan limits, home summary, and document retention. Deferred non-Starter features remain out of customer navigation unless separately implemented, tested, documented, and intentionally enabled.

New work against the frozen Build Load / New Load workflow requires one of these classifications:

- production blocker
- security, tenant-isolation, authentication, permission, CSRF, idempotency, or subscription enforcement fix
- data-loss, audit, observability, redaction, compliance, or support-diagnostic fix
- accessibility, visual-regression, responsive layout, live-stability, or no-overlap fix
- migration checksum, rollback, provider-boundary, or route-documentation correction

## Freeze Evidence

Repeatable local evidence for this freeze:

- `cargo test -p broker-frontend tms_shell`
- `cargo test -p broker-frontend product_surface`
- `powershell -ExecutionPolicy Bypass -File scripts/starter-tms-scope-freeze-check.ps1`
- `cargo check -p broker-frontend --target wasm32-unknown-unknown`
- `cargo check -p broker-backend`

Evidence files:

- `docs/tms-shell.md`
- `docs/starter-tms-scope-freeze.md`
- `scripts/starter-tms-scope-freeze-check.ps1`
- `apiroutes.md`
- `frontend/src/pages/tms_shell.rs`
- `frontend/src/app.rs`
- `frontend/src/features.rs`
- `frontend/styles.css`

## Frozen Browser Routes

Frozen customer-safe Starter routes:

- `/`
- `/tms`
- `/home`

Route expectations:

- Authenticated normal users opening `/` route to `/tms`.
- Unauthenticated users on `/tms` or `/home` route to `/login`.
- `/saber-admin/login` remains the separate admin login entry.
- Hidden feature routes stay unavailable to normal customers and redirect safely to `/tms` after session resolution.
- No unsafe `next`, `redirect`, `return_to`, hash, or query value is preserved into customer-shell redirects.

## Frozen API Route Families

Frozen Starter workflow route families include:

- `GET /api/auth/session`
- `POST /api/auth/logout`
- `GET /api/places/autocomplete?input=:query&limit=5`
- `GET /api/places/distance?origin=:description&destination=:description&origin_place_id=:place_id&destination_place_id=:place_id`
- `POST /api/loadboard/loads`
- `GET /api/starter-tms/entitlement`
- `POST /api/starter-tms/billing/checkout`
- `POST /api/starter-tms/billing/portal`
- `POST /api/starter-tms/billing/webhook`
- `POST /api/starter-tms/observability/events`
- `GET /api/starter-tms/observability/diagnostics`

## Frozen UX And Accessibility Contract

The frozen workflow requires:

- keyboard navigation across the left rail, fields, document checklist, validation fixes, mileage action, save, clear, and create controls
- visible focus rings and stable touch targets
- aria labels, `aria-pressed`, active-step state, form descriptions, field validation descriptions, live regions, status roles, and busy state for mileage estimation
- mobile layout and tablet layout with wrapped rail buttons, single-column fields, wrapped action buttons, readable cards, and no overlapping UI
- long text wrapping for company names, account labels, validation messages, document copy, mileage text, created-load identifiers, and review values
- button loading states for Create load and mileage estimation
- error announcement for validation, draft save, mileage failure, subscription denial, and create-load failure
- authenticated autocomplete boundary through the backend places proxy, with no browser-side Google key
- mileage states for pending, ready for estimate, estimating, ready, unavailable, retry, and refresh without fake mileage
- draft recovery notice after browser-local saved draft restore
- no hidden Feature Library, direct `/loads`, direct `/loads/new`, internal module navigation, provider payload, stack trace, raw API copy, Stripe secret, price id, SQL, token, credential, private note, margin, cost, demo row, placeholder module, or fake row exposure to normal customers

## Deferred Non-Starter Features

The following remain deferred outside this Build Load / New Load freeze unless a future task explicitly enables them for Starter customers:

- full internal Loads workspace access
- direct `/loads` or `/loads/new` navigation
- document upload and storage
- STLoads publish, queue, withdraw, close, or requeue controls
- tracking, Tasks, Customers, Carriers, Shippers, Locations, Documents, Accounting, Finance/Admin, Help, Messages, and Contact Log modules
- customer-safe load summary, status lifecycle, account settings, team/user management, help/support, plan-usage dashboard, and document retention until the later Starter product-shell tasks implement them

## Freeze Blockers

Release is blocked when any of the following occurs:

- focused Starter TMS frontend tests fail
- `scripts/starter-tms-scope-freeze-check.ps1` fails
- `apiroutes.md` no longer records the Starter route inventory and freeze evidence
- a normal customer can see hidden module navigation, direct internal route links, raw API labels, provider payloads, Stripe internals, permission constants, demo rows, placeholder modules, stack traces, credentials, tokens, private notes, margin, or cost
- keyboard-only users cannot reach the rail, fields, validation fixes, checklist, mileage action, save, clear, or create controls
- focus visibility, live error/status announcement, draft recovery notice, autocomplete usability, mileage states, mobile layout, tablet layout, or long text wrapping regresses
- `/`, `/tms`, `/home`, hidden-route redirects, session failure redirects, or autocomplete auth boundaries no longer match the frozen route contract

## API Impact

This scope freeze adds no backend API route, browser route, database migration, IBM deployment route, STLoads mutation route, Docker build/push, commit, git push, or deployment action.
