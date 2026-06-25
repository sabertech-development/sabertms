# Saber TMS

Rust, Axum, Leptos, and PostgreSQL scaffold for a transportation management system.

## Documentation

Start with `docs/saber-tms-comprehensive-guide.md` for the product overview, module map, architecture, setup, production configuration, release checks, and troubleshooting. Module-specific release gates and operational runbooks live in `docs/`.

## Environment

Copy `.env.example` into the local shell, container runtime, or Code Engine application secrets.

Required production variables:

```text
DATABASE_URL=postgres://user:password@host:5432/loadboard
DATABASE_SCHEMA=saber_tms
RUN_MIGRATIONS=true
LOADBOARD_BASE_URL=https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud
COOKIE_SECURE=true
```

Optional runtime variables:

```text
BIND_ADDR=127.0.0.1:3000
PORT=8080
RUST_LOG=info,broker_backend=info,tower_http=info
DEV_ADMIN_PASSWORD=<local-only password for seeded admin user>
```

`DATABASE_URL` points Saber TMS at the shared PostgreSQL database. `DATABASE_SCHEMA` isolates Saber-owned tables inside that database. `RUN_MIGRATIONS=true` runs the migrations at startup; use it deliberately in Code Engine so schema changes are intentional. `LOADBOARD_BASE_URL` points to the STLoads portal used for loadboard search integration.

Starter TMS place autocomplete and mileage use the server-side Google Maps key from `GOOGLE_MAPS_API_KEY`. IBM Code Engine deployments may also bind the same secret as `GOOGLE_MAPS_SECRET`; `GOOGLE_MAPS_SECRET_SYNCED_AT` is treated only as a sync timestamp and is not accepted as a key.

Migration discipline lives in `docs/migration-discipline.md`. Applied migrations must not be edited; add a new numbered migration and run `scripts/check-migration-manifest.ps1` before shipping schema work.
When `DEV_ADMIN_PASSWORD` is set, startup enables the seeded `admin` developer account with that password.

Before deploying to Code Engine, confirm the bound secret or environment group contains:

```text
DATABASE_URL
DATABASE_SCHEMA
RUN_MIGRATIONS
LOADBOARD_BASE_URL
COOKIE_SECURE
```

## Run

```powershell
cd C:\broker\frontend
trunk build --config Trunk.toml

cd C:\broker
cargo run -p broker-backend
```

## Verify

Run from the repository root:

```powershell
cargo fmt
cargo test --workspace
cargo check --workspace
```

Run from `frontend`:

```powershell
trunk build --config Trunk.toml
```

Repeat the operator workflow in `docs/search-verification.md` before pushing or deploying search changes.

## Auth Entry

`/` renders the full-screen Saber TMS splash screen and transitions to `/login` after 10 seconds. The operator dashboard is mounted at `/dashboard`.

## Search API

Implemented search routes:

```text
GET    /api/search
GET    /api/search/views
POST   /api/search/views
PUT    /api/search/views/:id
DELETE /api/search/views/:id
GET    /api/search/alerts
POST   /api/search/alerts
PUT    /api/search/alerts/:id
DELETE /api/search/alerts/:id
POST   /api/search/alerts/:id/test
GET    /api/loadboard/search
POST   /api/auth/register
GET    /api/customers/:id
GET    /api/carriers/:id
GET    /api/locations/:id
GET    /api/contacts/:id
```

Search permissions:

```text
search.read       -> every search request
search.loads      -> loads and loadboard
search.network    -> customers, carriers, locations, contacts, network
search.documents  -> documents and messages
search.accounting -> invoices
search.admin      -> events/audit
```

## Database

Migration files live in `backend/migrations`. When `DATABASE_SCHEMA` is set, the backend creates the schema if needed and uses `search_path = DATABASE_SCHEMA, public`.

Migration order:

```text
0001_auth.sql
0002_loadboard_core.sql
0003_network_core.sql
0004_search_permissions.sql
0005_search_indexes.sql
0006_saved_search_views.sql
0007_search_alerts.sql
0008_search_audit.sql
0009_auth_registration.sql
```
