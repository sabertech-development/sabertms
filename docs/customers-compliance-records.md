# Customer Compliance Records

Customer compliance records track customer-owned compliance evidence and required documents. Records are tenant-scoped by `company_name` and customer-scoped by `customer_id` in `customer_compliance_records`.

Stored compliance fields include:

- W-9 state
- Customer contracts
- Insurance requirements
- Tax exemption documents
- Data retention requirements
- Legal hold state
- Linked Documents record
- Effective and expiration dates
- Missing required state
- Owner and notes

`GET /api/customers/:id` includes `compliance_records` for the customer inspector. `GET /api/customers/:id/compliance-records` returns compliance records for direct review. `PUT /api/customers/:id/compliance-records` replaces the customer compliance list with company scope, CSRF, idempotency, permission checks, stable validation errors, and audit evidence.

The customer inspector surfaces expired, missing, insurance, data-retention, and legal-hold controls. Compliance records link to Documents through `document_id` and `document_name`, allowing the Documents workflow to own the file while Customers owns the customer-specific requirement state.

Every compliance mutation writes `customer_compliance_records_update` audit evidence with before and after snapshots, missing count, expired count, legal hold count, actor, company, customer id, correlation id, and idempotency key. Rollback classification for `0171_customer_compliance_records.sql` is recorded in `docs/migration-rollback-classification.md`.

This feature adds no IBM deployment route, external publication route, and no STLoads mutation path.
