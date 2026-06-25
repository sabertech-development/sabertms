# Saber TMS Comprehensive Guide

This guide is the starting point for understanding, running, operating, and extending Saber TMS. It complements the narrower release gates, route inventories, smoke scripts, and module-specific notes already stored in `docs/`.

## Product Summary

Saber TMS is a transportation management system for broker and operations workflows. The application combines customer-facing TMS entry points with internal build and review surfaces. The customer product shell lives at `/tms` and `/home`; the operational product routes live under the shared TMS shell; Saber Tech administrative tools stay isolated under `/saber-admin`.

The system is built around a few core principles:

- authenticated users enter a clean TMS product shell;
- backend API permissions and company scope are authoritative;
- Feature Library and Saber Admin surfaces are internal-only;
- production startup fails closed when required configuration is missing or unsafe;
- route, migration, and smoke-test documentation is part of the release contract.

## Architecture

The repository is a Rust workspace with two crates:

- `backend`: an Axum service that serves JSON APIs and the built frontend assets.
- `frontend`: a Leptos CSR application compiled by Trunk to WebAssembly.

The backend serves `/api/*` through Axum routers and uses a SPA fallback for browser routes. Static files are read from `frontend/dist`; immutable assets receive long cache headers, while `index.html` is served with `no-cache`. Precompressed `.gz` assets are served when available, and WASM assets prefer gzip even when the browser request does not send an explicit gzip header.

PostgreSQL is accessed with SQLx. Migrations live in `backend/migrations`; the current tree contains migrations through `0420_finance_factoring_notification_subscriptions.sql`. When `DATABASE_SCHEMA` is set, the backend creates and uses that schema through the PostgreSQL search path.

Runtime state is held in `AppState`:

- `AppConfig` for environment-derived configuration;
- optional `PgPool` for database-backed routes;
- search rate limiter;
- STLoads loadboard client.

## Repository Map

Important paths:

- `backend/src/main.rs`: backend entry point, API nesting, static asset fallback.
- `backend/src/api/`: HTTP route families.
- `backend/src/domain/`: domain models and response shapes used by API workspaces.
- `backend/src/db.rs`: database connection, migration, and seeded admin helpers.
- `backend/src/config.rs`: environment loading and startup validation.
- `backend/migrations/`: SQLx migrations.
- `frontend/src/app.rs`: browser route mounting, shell selection, top command search.
- `frontend/src/features.rs`: product feature registry, permissions, route metadata, dependencies.
- `frontend/src/nav.rs`: side navigation rail and module grouping.
- `frontend/src/pages/`: Leptos pages for TMS modules.
- `frontend/styles.css`: shared product-shell styling.
- `e2e/`: Playwright browser smoke and visual checks.
- `scripts/`: PowerShell release gates, route checks, migration checks, and smoke scripts.
- `docs/`: operational documentation, module contracts, release gates, and readiness evidence.

## Product Surfaces

### Public And Auth Surfaces

- `/` renders the public Saber TMS splash and transitions to login.
- `/login` is the normal customer/operator login route.
- `/signup` is the normal customer signup route when mounted.
- `/saber-admin/login` is the separate Saber Tech admin login route.

### Customer TMS Shell

`/tms` and `/home` render the customer-safe Saber TMS shell. The shell hydrates identity from `GET /api/auth/session` and signs out through `POST /api/auth/logout`.

The shell presents:

- company/account identity;
- product navigation rail;
- global command search;
- refresh action;
- New Load action;
- customer-safe module routes.

The customer shell must not expose Feature Library controls, Saber Admin links, provider payloads, stack traces, SQL, credentials, Stripe internals, margin, cost, or raw deployment details.

### TMS Product Routes

The shared TMS shell mounts these route families:

- Operations: `/operations`, `/dashboard`, `/search`, `/loads`, `/loads/new`, `/tasks`, `/load-boards`, `/tracking`, `/ltl-orders`, `/edi`, `/documents`, `/document-templates`.
- Network: `/customers`, `/shippers`, `/assets`, `/carriers`, `/locations`.
- Finance: `/rates`, `/reporting`, `/accounting`, `/factoring`, `/carrier-payments`, `/ifta`, `/fuel`.
- Admin: `/settings`, `/integrations`, `/compliance`, `/audit`, `/search-quality`.
- Support: `/help`, `/messages`, `/contact-log`.

Detail routes are mounted for records such as loads, tasks, LTL orders, customers, assets, carriers, locations, documents, invoices, messages, and contact-log entries.

### Internal Admin Surface

`/saber-admin` and `/saber-admin/feature-library` are reserved for internal Saber Tech access. The required internal permission is `sabertech.admin.access`. Ordinary product permissions such as finance reads, search admin, or company admin do not unlock the Feature Library.

## Module Inventory

The product registry in `frontend/src/features.rs` is the source of truth for browser route, label, group, status, dependency, visibility, and read API metadata.

| Group | Modules |
| --- | --- |
| Customer shell | Saber TMS |
| Operations | Command Center, Search, Dashboard, Loads, Tasks, Load Boards, Tracking, LTL Orders, EDI / Tenders, Documents, Doc Templates |
| Network | Customers, Shippers, Carriers, Assets, Locations |
| Finance | Rates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, Fuel |
| Admin | Settings, Integrations, Compliance, Audit, Search Quality |
| Support | Help, Messages, Contact Log |
| Internal admin | Saber Admin, Feature Library |

Feature status values include `Frozen`, `Production`, `V1`, `Planned`, `Experimental`, `Internal`, and `Unknown`. A module can be route-backed and visible in internal review while still requiring backend permission and company-scope enforcement before data is returned.

## Backend API Families

All APIs are nested under `/api`.

Primary route families:

- `/api/health`
- `/api/auth`
- `/api/customers`
- `/api/assets`
- `/api/carriers`
- `/api/shippers`
- `/api/locations`
- `/api/ltl`
- `/api/contacts`
- `/api/documents`
- `/api/document-templates`
- `/api/messages`
- `/api/operations`
- `/api/places`
- `/api/starter-tms`
- `/api/saber-admin`
- `/api/admin/audit`
- `/api/admin/compliance`
- `/api/admin/integrations`
- `/api/admin/search-quality`
- `/api/admin/settings`
- `/api/tasks`
- `/api/accounting/invoices`
- `/api/finance/accounting`
- `/api/finance/carrier-payments`
- `/api/finance/factoring`
- `/api/finance/fuel`
- `/api/finance/ifta`
- `/api/finance/rate-books`
- `/api/finance/rates`
- `/api/finance/reports`
- `/api/help`
- `/api/loadboard`
- `/api/dashboard`
- `/api/search/recent`
- `/api/search/alerts`
- `/api/search/quality`
- `/api/search/views`
- `/api/search`

`apiroutes.md` is the detailed route inventory and release-contract document. Keep it current whenever browser routes, API routes, permission requirements, or post-deploy smoke expectations change.

## Data And Migrations

Migrations are applied by SQLx when `RUN_MIGRATIONS=true`. Migration discipline is strict:

- do not edit migrations after they have been applied to a shared or production-like database;
- add a new numbered migration for every schema change;
- prefer idempotent DDL such as `create table if not exists`, `add column if not exists`, and `create index if not exists`;
- keep statements compatible with `DATABASE_SCHEMA` and the runtime `search_path`;
- classify each migration in `docs/migration-rollback-classification.md`;
- update `docs/migration-manifest.sha256`;
- run the migration guard scripts before shipping schema work.

Required migration guard:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-migration-manifest.ps1
powershell -ExecutionPolicy Bypass -File scripts/check-migration-rollback-classification.ps1
```

## Configuration

The backend reads configuration from environment variables through `AppConfig::from_env()`.

Core runtime variables:

| Variable | Purpose |
| --- | --- |
| `DATABASE_URL` | PostgreSQL connection string. Required for production startup. |
| `DATABASE_SCHEMA` | Saber-owned PostgreSQL schema. `STLOADS_DATABASE_SCHEMA` is accepted as a fallback alias. |
| `RUN_MIGRATIONS` | Enables SQLx migrations at startup when set to `1`, `true`, or `yes`. |
| `COOKIE_SECURE` | Requires secure cookies in production. |
| `BIND_ADDR` | Explicit bind address, such as `127.0.0.1:3000`. |
| `PORT` | Alternate port binding for container platforms. |
| `PUBLIC_BASE_URL` | Public HTTPS URL required by production validation. |
| `LOADBOARD_BASE_URL` | STLoads target. Production validation requires the approved Code Engine URL. |
| `DATABASE_SECRET_REF` | Production secret reference for the database URL. Must be a reference, not a raw secret value. |
| `SESSION_SECRET_REF` | Production secret reference for session signing. |
| `STLOADS_SECRET_REF` | Production secret reference for STLoads when provider integration is enabled. |
| `STLOADS_PROVIDER_ENABLED` | Enables or disables STLoads provider use. Defaults to enabled. |
| `OPERATIONS_FREEZE_MODE` | Enables operations freeze behavior. |
| `GOOGLE_MAPS_API_KEY` | Server-side Google Maps key for places and distance. |
| `GOOGLE_MAPS_SECRET` | Accepted Google Maps secret alias. |
| `SAFER_WEB_API_KEY` | Server-side SAFER key for broker validation. |
| `SAFER_WEB_KEY` / `SAFER_API_KEY` | Accepted SAFER key aliases. |
| `CODE_ENGINE_APP_NAME` | IBM Code Engine app name for production validation. |
| `CODE_ENGINE_PROJECT` | IBM Code Engine project for production validation. |
| `CODE_ENGINE_REGION` | IBM Code Engine region for production validation. |
| `SABERTECH_ADMIN_PASSWORD` | Production bootstrap password for the seeded Saber Tech admin account. |
| `DEV_ADMIN_PASSWORD` | Local-only legacy seeded admin password. |

Production startup validation requires database URL, schema, migrations, secure cookies, HTTPS public URL, the exact approved STLoads target, secret references, Code Engine metadata, and a safe Saber Tech admin bootstrap password. Validation errors are redacted to safe keys and messages.

The approved STLoads production target is:

```text
https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/
```

## Local Development

Install Rust, the WASM target, Trunk, Node dependencies, and Playwright browsers as needed for the workflows you plan to run.

Build the frontend:

```powershell
cd C:\broker\frontend
trunk build --config Trunk.toml
```

Run the backend:

```powershell
cd C:\broker
cargo run -p broker-backend
```

The backend defaults to `127.0.0.1:3000` when no bind variables are set.

Useful local checks:

```powershell
cargo fmt
cargo test --workspace
cargo check --workspace
```

Frontend build check:

```powershell
cd C:\broker\frontend
trunk build --config Trunk.toml
```

Playwright examples:

```powershell
npm run test:e2e:search
npm run test:e2e:operations
npm run test:e2e:post-deploy:dashboard:browser
npm run test:reporting:e2e
```

## Release And Verification

Use focused verification for the part of the system being changed. The repo contains many module-specific release gates in `scripts/`.

Common verification layers:

- Rust formatting and tests: `cargo fmt`, `cargo test --workspace`, `cargo check --workspace`.
- Frontend build: `trunk build --config Trunk.toml`.
- Migration integrity: `scripts/check-migration-manifest.ps1` and `scripts/check-migration-rollback-classification.ps1`.
- Browser smoke: Playwright specs in `e2e/`.
- Route and docs gates: PowerShell scripts named after the module or release contract.
- Post-deploy smoke: credential-driven scripts that verify authenticated browser and API behavior.

Examples:

```powershell
npm run test:search:release-gate
npm run test:command-center:release-gate
npm run test:e2e:starter-tms:navigation
npm run test:reporting:ready
npm run test:e2e:post-deploy:reporting
```

Post-deploy smoke credentials must come from the environment or secret manager, never from committed files.

## Security And Permissions

Security boundaries are enforced server-side. Frontend routing and navigation should make the product feel clean, but API routes remain the source of truth for authentication, authorization, company scope, CSRF, idempotency, rate limiting, and redacted errors.

Important permission rules:

- `sabertech.admin.access` unlocks internal Saber Tech surfaces.
- Ordinary customer, broker, dispatcher, operator, trial, and company-admin permissions do not unlock Feature Library.
- Finance routes carry finance-specific read permissions.
- Admin routes carry admin-specific read permissions.
- Search permissions are scoped by search surface.
- Mutating routes should use the relevant CSRF and idempotency contract documented for that route.

Customer-visible surfaces must avoid leaking:

- credentials, cookies, tokens, database URLs, secret values, and secret references;
- provider payloads, STLoads internals, raw Google/SAFER responses, SQL, stack traces;
- Stripe secret keys, price ids, customer ids, subscription ids;
- margin, cost, private notes, carrier-private details;
- raw deployment commands, IBM internals, Docker commands, git push behavior;
- fake rows, demo data, placeholder records, or cross-company records.

## Integrations

### STLoads

STLoads powers loadboard search and posting workflows. The backend client is created from `LOADBOARD_BASE_URL`. Production validation accepts only the approved Code Engine URL. STLoads provider credentials belong in server-side secret references and must not be sent to the browser.

### Google Places And Distance

Place autocomplete and distance estimation use server-side Google Maps configuration. The browser calls Saber TMS routes such as `/api/places/autocomplete` and `/api/places/distance`; the Google key stays on the server.

### SAFER/FMCSA

Broker validation uses server-side SAFER configuration. Broker authority, MC number, DOT number, BOC-3, FMCSA profile confirmation, and KYC readiness gates are part of Starter and production-readiness checks.

### Stripe And Entitlement

Starter billing and entitlement routes live under `/api/starter-tms`. Stripe secret keys, webhook secrets, price ids, customer ids, and subscription ids must never appear in customer-visible UI or committed evidence.

## Operational Runbooks

Use the narrow docs for detailed operations:

- `docs/tms-shell.md`: customer shell, Starter TMS batches, route boundaries, and unsafe-content exclusions.
- `docs/migration-discipline.md`: migration rules and guard scripts.
- `docs/starter-tms-production-launch-gate.md`: Starter launch criteria.
- `docs/starter-push-incident-runbook.md`: Starter/STLoads push incident handling.
- `docs/finance-admin-post-deploy-smoke.md`: Finance/Admin post-deploy smoke.
- `docs/search-verification.md`: search operator verification workflow.
- `docs/dashboard-post-deploy-smoke-test.md`: dashboard smoke coverage.
- `docs/command-center-final-release-acceptance-gate.md`: command center release gate.
- `docs/*-production-signoff*`, `docs/*-acceptance*`, and `docs/*-route-failure*`: module-specific release gates and failure matrices.

When adding a new module or broad workflow, add:

- route docs in `apiroutes.md`;
- module-specific acceptance docs under `docs/`;
- a repeatable script under `scripts/` when static checks can prevent regressions;
- browser smoke coverage when the feature is user-facing;
- migration classification and manifest entries when schema changes are included.

## Troubleshooting

### Backend exits during startup

Check production validation keys first. Missing `DATABASE_URL`, `DATABASE_SCHEMA`, `RUN_MIGRATIONS`, `COOKIE_SECURE`, `PUBLIC_BASE_URL`, secret references, Code Engine metadata, or the exact STLoads URL can stop startup intentionally.

### Browser route shows a blank page

Build the frontend with Trunk, confirm `frontend/dist/index.html` exists, then check browser console output. If the route is permission-gated, verify `GET /api/auth/session` and the expected route permission.

### API returns `authentication_required`

Confirm the session cookie is present, login succeeded, and the route is using the correct public or admin auth entry. Saber Admin and customer TMS login routes are intentionally separate.

### API returns 403

Confirm the signed-in account has the required route permission and company scope. A permission-gated 403 is acceptable in smoke tests only when it is stable, redacted, and contains no private rows.

### Search is rate limited

The search route uses an in-memory rate limiter. Repeated unauthenticated requests can return `429 Too Many Requests` before provider or database work is attempted.

### Migration checks fail

Do not edit an applied migration to make the check pass. Add a new migration for schema changes, update rollback classification, update the manifest with the new file hash, and rerun both migration guard scripts.

### Production STLoads validation fails

Use the exact approved target including the trailing slash:

```text
https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/
```

Preview, local, staging, missing, ambiguous, or slashless values intentionally fail production validation.

## Documentation Maintenance

Keep this guide high-level. Put detailed workflows, acceptance matrices, and route-specific behavior in focused docs, then link them here when they become central to operating the TMS.

Before shipping documentation changes:

- scan for secrets, credentials, raw payloads, and private customer data;
- verify route names against `frontend/src/app.rs`, `frontend/src/features.rs`, and `backend/src/api/mod.rs`;
- verify config keys against `backend/src/config.rs`;
- keep `README.md` pointing readers to the current canonical docs;
- run focused docs or route scripts when a release gate depends on the wording.
