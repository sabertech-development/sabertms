# Customer External Identifiers

Customer external identifiers provide tenant-scoped references to systems outside the local customer table. The data is stored in `customer_external_identifiers` by `backend/migrations/0180_customer_external_identifiers.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/external-identifiers`, and `PUT /api/customers/:id/external-identifiers`.

Supported identifier types are accounting system id, EDI partner id, CRM id, STLoads id, portal id, and legacy import id. Each customer can store one identifier of each type, and each identifier type/value pair is unique within a company where required.

Identifier values are permission-gated. Customer detail responses return `external_identifiers` only to permissioned users and otherwise redact the identifier list. The explicit identifier read route requires external identifier permission. Mutations require customer admin permission, company scope, CSRF `customers.v1`, idempotency, stable external identifier validation errors, and `customer_external_identifiers_update` audit evidence with before and after values.

This feature adds no IBM deployment route, external publication route, or STLoads mutation path. Run `scripts/customers-external-identifiers-check.ps1` after changing external identifier storage, validation, inspector rendering, route documentation, permission redaction, audit behavior, or rollback classification.
