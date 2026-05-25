# New Load release runbook

This runbook controls production release for `/loads/new` and its local Saber TMS load creation routes. It adds no backend route.

## Code Engine release alignment

Before release, verify the active Code Engine application revision is using the intended image, git commit, route map, environment group, and secret bindings. The application must be configured with production-safe values for:

- `DATABASE_URL`
- `DATABASE_SCHEMA`
- `RUN_MIGRATIONS`
- `COOKIE_SECURE`
- `APP_BASE_URL`
- `LOADBOARD_BASE_URL`

Credentials, tokens, database URLs, cookie values, and secret manager values must not be copied into release notes, runbook evidence, browser logs, or client observability events.

## Route surface

Browser route:

- `/loads/new`

Session and lookup dependencies:

- `GET /api/auth/session`
- `GET /api/customers`
- `GET /api/locations`
- `GET /api/carriers`
- `GET /api/loadboard/loads/requirements`
- `GET /api/loadboard/loads/templates`
- `GET /api/loadboard/loads/tenders`

Mutation routes:

- `POST /api/loadboard/loads`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/loads/templates/:template_id/create-load`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`

Post-create and audit verification routes:

- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`

STLoads publication remains separate and is not triggered by `/loads/new`. Any later handoff must use the explicit operator route `POST /api/loadboard/stloads/push?load_id={load_id}`.

## Permission and middleware checks

Release is blocked unless these controls are verified against the route surface:

- `loads.create` gates New Load create, validation, template create, and tender decision routes.
- `loads.accounting` gates customer rate, carrier cost, accessorial expectations, margin preview, and all financial visibility.
- `loads.documents` gates document readiness fields and document-specific controls.
- `x-sabertms-csrf: loads.v1` is required on mutation routes.
- `idempotency-key` is required on final `POST /api/loadboard/loads` creation.
- Company scope comes from the authenticated session, not from browser-owned payload fields.
- `search_audit_log` entries use redacted filters and do not expose credentials, tokens, contacts, references, rates, margins, financial values, SQL, stack traces, or provider payloads.

## Migration checks

Before opening the Code Engine revision:

- Confirm all New Load route migrations have been applied or explicitly marked not required for the release.
- Confirm rollback notes exist for any migration that affects load creation, requirements, templates, tenders, audit, or idempotency.
- Confirm `RUN_MIGRATIONS` behavior matches the release plan.
- Confirm the active revision is compatible with the current database schema before traffic is shifted.

## Smoke checks

Run smoke checks only with authorized operator credentials supplied through environment variables or secret manager references. No demo, placeholder, or production dummy loads may be created.

Required checks:

- auth: open `/loads/new`, verify `GET /api/auth/session` returns an authenticated company-scoped user.
- validation: submit an incomplete draft and verify browser blockers appear before final create.
- validation route: call `POST /api/loadboard/loads/import/validate` with a safe test-company payload and verify no load row is created.
- create: submit one approved safe test-company load through `POST /api/loadboard/loads` when smoke policy permits creation.
- detail redirect: verify successful create routes to `/loads/:load_id` and `GET /api/loadboard/loads/:id` returns the created load inside the same company scope.
- audit: verify `search_audit_log` contains sanitized create evidence without credentials, tokens, contacts, references, rates, margins, or financial values.
- documents: verify required document readiness is visible only to permitted users.
- accounting: verify financial fields are hidden or denied without `loads.accounting`.
- STLoads separation: verify local create does not call `POST /api/loadboard/stloads/push?load_id={load_id}`.

## Rollback criteria

Rollback criteria:

- `/loads/new` fails to render after Code Engine deployment.
- `GET /api/auth/session` returns unexpected 401, 403, 500, or cross-company identity.
- `POST /api/loadboard/loads` returns unexpected 400, 403, 409, 429, or 500 for a valid authorized create.
- Create succeeds without `loads.create`, `x-sabertms-csrf: loads.v1`, or `idempotency-key`.
- Detail redirect fails after a successful create.
- Created load cannot be read through `GET /api/loadboard/loads/:id`.
- Audit evidence is missing or exposes restricted values.
- Financial fields are visible or accepted without `loads.accounting`.
- Document controls are visible or accepted without `loads.documents`.
- Local New Load creation triggers STLoads publication.
- Code Engine revision logs show route panics, migration errors, database connection failures, or repeated readiness failures.

Rollback action must return traffic to the last known good Code Engine revision or image compatible with the current database schema, then repeat auth, create denial, list/detail read, and audit smoke checks.

## Post-deploy checks

Post-deploy checks:

- auth: authenticated operator session is correct and company-scoped.
- create: valid authorized create succeeds only through `POST /api/loadboard/loads`.
- detail redirect: successful create opens `/loads/:load_id`.
- audit: sanitized `search_audit_log` evidence exists for validation, create, template create, or tender decision activity.
- permissions: create, accounting, documents, and STLoads controls match the authenticated permission set.
- empty state: `/loads/new` shows no fake customers, carriers, rates, documents, load rows, or placeholder business records.
- degraded state: lookup or transport failures preserve the draft and do not create local fake rows.

## Completion evidence

Record the Code Engine revision, image digest or tag, git commit, smoke result, rollback owner, and any blocked route before release signoff. Do not record credentials, tokens, database URLs, cookie values, production customer references, rates, margins, contact values, or restricted notes.
