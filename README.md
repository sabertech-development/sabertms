# Saber TMS

Rust, Axum, Leptos, and PostgreSQL scaffold for a transportation management system.

## Environment

Copy `.env.example` into your deployment environment and set `DATABASE_URL` to the loadboard PostgreSQL database.

Required for database-backed auth:

```text
DATABASE_URL=postgres://user:password@host:5432/loadboard
DATABASE_SCHEMA=saber_tms
RUN_MIGRATIONS=true
COOKIE_SECURE=true
```

## Run

```powershell
trunk build --config frontend/Trunk.toml
cargo run -p broker-backend
```

## Verify

```powershell
cargo fmt
cargo test --workspace
cargo check --workspace
```

## Database

Migration files live in `backend/migrations`. When `DATABASE_SCHEMA` is set, the backend creates the schema if needed and uses `search_path = DATABASE_SCHEMA, public`.
