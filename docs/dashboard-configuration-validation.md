# Dashboard Configuration Validation

## Scope

Dashboard configuration validation runs at startup before database connection, migrations, route serving, or dashboard traffic. The application must fail safely with clear server logs when required configuration is missing or unsafe.

This validation protects dashboard database access, loadboard integration, auth cookies, and export behavior.

## Required Variables

`DATABASE_URL` is required. It must point to the PostgreSQL database used by Saber TMS dashboard routes.

`DATABASE_SCHEMA` is required. It must isolate Saber-owned dashboard tables and preferences inside the shared database.

`RUN_MIGRATIONS` is required to be true for production startup validation so dashboard migrations are applied intentionally before routes serve traffic.

`LOADBOARD_BASE_URL` is required. It must be an `http://` or `https://` URL without whitespace and must point to the STLoads loadboard portal or approved loadboard service endpoint.

`COOKIE_SECURE` is required to be true for production startup validation so `sabertms_session` cookies are secure behind Code Engine HTTPS.

`DEV_ADMIN_PASSWORD` is optional. When present, it must be at least 8 characters. It is only for developer-admin bootstrap and must not be stored in source control.

## Validation Areas

Database:

- `DATABASE_URL` must be present.
- `DATABASE_SCHEMA` must be present.
- `RUN_MIGRATIONS=true` must be explicit.
- Startup must stop before serving dashboard routes when database configuration is missing.

Loadboard:

- `LOADBOARD_BASE_URL` must be present and URL-shaped.
- Failed validation prevents loadboard push controls from reaching a misconfigured runtime.

Auth:

- `COOKIE_SECURE=true` is required for production.
- Missing secure cookie configuration is a startup error, not a runtime warning.
- Developer admin bootstrap password is validated only when supplied.

Export:

- Dashboard export depends on database configuration, auth, permission checks, CSRF, and route audit.
- Missing database or auth configuration prevents export routes from serving unsafe or unaudited responses.

## Failure Behavior

The application must fail safely at startup when configuration is invalid.

Server logs must include `dashboard configuration invalid` and the failing variable names. Logs must not print raw secret values, database passwords, session cookies, bearer tokens, or full connection strings.

The process exits before binding the HTTP listener, connecting to the database, running migrations, activating the developer admin account, or serving dashboard routes.

## Route Coverage

Configuration validation protects these dashboard route families:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/health`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/refresh`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export`

This document adds no backend route.

## Production Gate

Dashboard configuration validation is complete only when:

- startup rejects missing required environment variables
- database, loadboard, auth, and export configuration are covered
- server logs name missing variables without leaking secret values
- invalid configuration fails before the listener is bound
- route documentation names affected dashboard routes
