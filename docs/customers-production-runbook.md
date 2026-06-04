# Customers Production Runbook

This runbook covers production incidents for the Saber TMS Customers workspace and customer-owned API routes. It adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.

## Incident Triage Rules

- Record the route, operation, status, stable error code, correlation id, authenticated user role, company-safe label, and first detected time.
- Do not paste credentials, session cookies, bearer tokens, unrestricted contact values, financial values, EDI/API secrets, raw SQL errors, stack traces, or unrestricted export bodies into tickets or evidence.
- Preserve current customer audit evidence before retrying archive, restore, merge, import, export, credit, billing, or EDI/API profile actions.
- Keep customer mutations paused when company scope, permission, CSRF, idempotency, audit, or redaction behavior is uncertain.

## Customer Route Failures

Diagnosis steps:

- Check authentication, company scope, permissions, CSRF, idempotency, and stable error code behavior for the affected route.
- Group route observations by route, operation, correlation id, status, company-safe label, and stable error code.
- Identify whether list, detail, contacts, locations, billing, documents, service, tender, contract, audit, archive, restore, or route-owned search hydration is affected.

Rollback or forward-fix steps:

- Prefer a forward fix for isolated validation, permission, redaction, query-shape, or frontend route-state regressions.
- Roll back only to a schema-compatible application revision after confirming customer migrations remain compatible with the active database.
- Keep unsafe customer actions disabled until auth, company scope, permissions, CSRF, idempotency, and audit evidence recover.

Smoke checks:

- `GET /api/auth/session` returns an authenticated operator with expected customer permissions.
- `GET /api/customers` returns company-scoped rows or an empty list without demo records or stack traces.
- `GET /api/customers/:id` returns detail for an in-company customer and `not_found` for a guessed or cross-company id.

## Import Failures

Diagnosis steps:

- Review `customer_import_failures_total`, parser errors, validation errors, duplicate lookup failures, audit failures, and import validation response counts.
- Confirm input format, row count, required fields, duplicate keys, company scope, and whether validation-only behavior reports `created_count: 0`.
- Verify the operator has customer create/read permissions and that `x-sabertms-csrf: customers.v1` is present for browser-origin import validation.

Rollback or forward-fix steps:

- Do not retry bulk imports until validation-only smoke passes with the corrected source file.
- Forward-fix parser, duplicate lookup, validation mapping, or audit regressions before accepting another batch.
- Roll back only when the active application revision causes repeatable import failures and schema compatibility is confirmed.

Smoke checks:

- `POST /api/customers/import/validate` rejects malformed rows with stable errors.
- `POST /api/customers/import/validate` accepts a minimal valid row set without creating records.
- Import audit evidence records route, actor, row counts, rejected count, accepted count, and correlation id.

## Export Failures

Diagnosis steps:

- Review `customer_export_failures_total`, export row count samples, permission state, redaction policy, audit failures, and correlation ids.
- Confirm export filters are company-scoped, row volume is approved, and restricted fields remain redacted when permission is missing.
- Check whether the failure is query, CSV generation, permission, redaction, audit, or browser download behavior.

Rollback or forward-fix steps:

- Disable or permission-gate export while redaction, audit, or volume controls are suspect.
- Forward-fix export filters, redaction, audit dependency, or permission mapping before retrying.
- Roll back only when export failures are revision-specific and the current schema remains compatible.

Smoke checks:

- `GET /api/customers/export` returns scoped CSV for a permitted operator.
- `GET /api/customers/export` is denied or redacted for an operator without export or restricted-field permissions.
- Export audit evidence records actor, filters, row count, redacted fields, and correlation id.

## Duplicate Merge Issues

Diagnosis steps:

- Review duplicate detection count, duplicate candidates, primary customer id, duplicate customer id, review decisions, and merge audit evidence.
- Confirm primary and duplicate records belong to the same company before any merge action.
- Check whether duplicate spike alerts correlate with imports, search normalization, address changes, or customer name changes.

Rollback or forward-fix steps:

- Pause merge actions until a data owner validates candidate clusters.
- Forward-fix normalization, candidate scoring, cross-company checks, or merge audit gaps before reopening merge workflows.
- Restore incorrectly merged records only from audit snapshots and only after database owner review.

Smoke checks:

- `GET /api/customers/duplicates` returns company-scoped candidates only.
- `POST /api/customers/merge` rejects cross-company or missing merge pairs.
- Duplicate review and merge actions write before/after audit evidence.

## Credit Hold Issues

Diagnosis steps:

- Check credit status, status reason, billing rules, credit field permissions, customer detail redaction, and New Load blocked state.
- Confirm users without credit permission cannot see restricted credit fields.
- Review audit evidence for credit limit, payment terms, blocked status, credit hold, and hold reason changes.

Rollback or forward-fix steps:

- Do not clear credit hold without authorized finance approval and an audit reason.
- Forward-fix permission, redaction, status mapping, or billing rule regressions before re-enabling credit actions.
- Roll back only after confirming no incompatible customer status or billing migration is involved.

Smoke checks:

- `GET /api/customers/:id` redacts credit fields for non-permissioned operators.
- Credit hold customers show New Load blocked in the customer detail workflow.
- Authorized credit changes write customer audit evidence with actor, before/after state, and reason.

## EDI/API Profile Issues

Diagnosis steps:

- Review `customer_edi_api_setup_failures_total`, validation errors, partner id, endpoint, supported documents, health state, audit failures, and correlation ids.
- Confirm EDI/API profile routes use customer EDI/API permission, CSRF, idempotency, company scope, and audit evidence.
- Identify whether failed setup is isolated to validation, persistence, audit, or downstream integration configuration.

Rollback or forward-fix steps:

- Block customer go-live until the EDI/API profile saves and audits successfully.
- Forward-fix profile validation, persistence, audit, or permission failures before retrying setup.
- Roll back only when the failure is revision-specific and EDI/API profile migration compatibility is confirmed.

Smoke checks:

- `GET /api/customers/:id/edi-api-profile` returns a company-scoped profile or default state.
- `PUT /api/customers/:id/edi-api-profile` rejects invalid setup with stable validation errors.
- Successful EDI/API profile update writes audit evidence and does not expose credentials.

## Closure Checklist

- Diagnosis steps are recorded with sanitized route, error, owner, and correlation evidence.
- Rollback or forward-fix steps are chosen and recorded with schema compatibility notes.
- Smoke checks pass or the failed route remains explicitly release blocked.
- Any customer data changes are supported by customer audit evidence.
- Operators are told whether the customer workflow is restored, degraded, or still blocked.
