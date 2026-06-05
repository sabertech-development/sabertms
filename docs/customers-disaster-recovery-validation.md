# Customer Disaster Recovery Validation

Customer disaster recovery validation proves that restored customer data remains complete, tenant-scoped, redacted, and ready for operator use after a database restore, rollback, or recovery drill. It adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.

## Restore Evidence

Record the backup id, restore target, source database, restore start and completion timestamps, migration set, tested revision, tested image or runtime, validation owner, RTO result, RPO result, and recovery environment. Production readiness is blocked until the customer recovery signoff owner records the validation result and every recovery gap has an owner and disposition.

## Route Validation

After restore, validate customer list and detail routes plus every restored customer-owned section:

- `GET /api/customers`
- `GET /api/customers/:id`
- `GET /api/customers/:id/contacts`
- `GET /api/customers/:id/locations`
- `GET /api/customers/:id/billing-rules`
- `GET /api/customers/:id/documents/requirements`
- `GET /api/customers/:id/service-rules`
- `GET /api/customers/:id/tender-rules`
- `GET /api/customers/:id/contracts`
- `GET /api/customers/:id/notes`
- `GET /api/customers/:id/activity`
- `POST /api/customers/import/validate`
- `POST /api/customers/import`
- `GET /api/customers/export`

Validation evidence must include restored row counts, selected customer ids, section availability, import validation result, import execution control, export row count, audit event count, and route status. Use real restored company-scoped records only; do not satisfy validation with demo rows, placeholder rows, fabricated browser data, or cross-company fixtures.

## Tenant Isolation

Tenant isolation must be verified after every restore. Customer list, detail, contacts, locations, billing rules, document requirements, service rules, tender rules, contracts, notes, audit events, imports, and exports must remain scoped to the authenticated company. Guessed cross-company customer ids must return `not_found`, `forbidden`, or another stable non-leaking customer error without exposing names, contacts, external ids, notes, audit payloads, or financial values.

## Redaction

Redaction must be rechecked after restore for billing fields, credit fields, rate and margin fields, invoice and claim amounts, external identifiers, privacy-classified fields, sensitive notes, notification message content, audit payloads, and exports. Unpermissioned validation evidence must show restricted values as redacted or omitted.

## Gaps And Signoff

Every recovery gap must record owner, severity, affected company, affected route, affected data class, business impact, remediation or accepted-risk note, and signer. Production signoff is blocked while any customer restore gap lacks an owner, disposition, tenant-isolation result, or redaction result.

Run `scripts/customers-disaster-recovery-validation-check.ps1` after changing customer recovery validation docs, route coverage, redaction policy, route documentation, or task tracking.
