# Operations Production Configuration Validation

This gate validates that Saber TMS Operations has safe production configuration before serving operator traffic. The application must fail startup or mark readiness failed when required production configuration is missing, unsafe, or not backed by approved secret references.

## Startup Gate

Production startup runs `AppConfig::validate_operations_production_startup` before binding traffic. Unsafe configuration returns exit code `78` with operator-safe output from `AppConfig::operations_production_error_message`.

Validation output must name the failing configuration key and a safe reason only. It must not print database URLs, secret values, auth header values, cookie values, provider credentials, raw provider payloads, private notes, cost data, margin data, or customer contact details.

## Required Environment

Required production environment variables:

- `DATABASE_URL`
- `DATABASE_SCHEMA`
- `RUN_MIGRATIONS=true`
- `COOKIE_SECURE=true`
- `PUBLIC_BASE_URL`
- `LOADBOARD_BASE_URL`
- `DATABASE_SECRET_REF`
- `SESSION_SECRET_REF`
- `STLOADS_SECRET_REF` when `STLOADS_PROVIDER_ENABLED=true`
- `CODE_ENGINE_APP_NAME`
- `CODE_ENGINE_PROJECT`
- `CODE_ENGINE_REGION`

`PUBLIC_BASE_URL` and `LOADBOARD_BASE_URL` must be HTTPS URLs in production. Local HTTP URLs are not valid for production startup.

## Secret Reference Rules

- Secret reference variables must contain approved secret reference names only.
- Secret reference variables must not contain inline credentials, URLs, key-value pairs, raw auth material, or provider credential bodies.
- `DATABASE_SECRET_REF` identifies the approved database secret source.
- `SESSION_SECRET_REF` identifies the approved session signing secret source.
- `STLOADS_SECRET_REF` identifies the approved STLoads provider secret source when STLoads integration is enabled.
- Disabling STLoads with `STLOADS_PROVIDER_ENABLED=false` removes the STLoads secret requirement but does not disable company scope, auth, audit, or Operations read safety.

## Cookie And CSRF Safety

- `COOKIE_SECURE=true` is required for production.
- Auth cookies must remain HTTP-only, same-site, and path-scoped by the auth cookie writer.
- CSRF settings remain route-owned by the API modules:
  - Dashboard mutations use `x-sabertms-csrf: dashboard.v1`.
  - Load, Load Board, EDI, and Tracking mutations use `x-sabertms-csrf: loads.v1`.
  - Task mutations use `x-sabertms-csrf: tasks.v1`.
- Production configuration validation must not weaken or bypass CSRF requirements.

## Provider Flags

- `STLOADS_PROVIDER_ENABLED` defaults to enabled.
- When enabled, STLoads requires `STLOADS_SECRET_REF`.
- Provider failures must not expose credentials in readiness, logs, route docs, exports, or browser errors.
- STLoads remains the loadboard of record.

## Code Engine Runtime Settings

The Code Engine runtime must provide:

- app name
- project name
- region
- public HTTPS URL
- secure cookie setting
- database secret reference
- session secret reference
- provider secret reference when STLoads is enabled

The application must not serve production traffic when these settings are missing.

## Verification

Required checks:

- `cargo test -p broker-backend operations_production_validation`
- `cargo test -p broker-backend operations_production_configuration_validation_has_startup_gate`
- `powershell -ExecutionPolicy Bypass -File scripts/operations-production-configuration-check.ps1`

## Release Blockers

Production release is blocked when:

- required environment variables are missing
- database URL or schema is missing
- migrations are not explicitly enabled for startup validation
- secure cookies are disabled
- public URL is not HTTPS
- STLoads URL is not HTTPS
- required secret references are missing or contain inline credential material
- Code Engine app, project, or region is missing
- STLoads is enabled without an approved provider secret reference
- validation output exposes restricted values
- route documentation does not mention the startup/readiness gate
