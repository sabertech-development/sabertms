# Customer Portal Access

Customer portal access links portal users to customer records and defines which customer-owned record classes each portal user may see. Access is tenant-scoped by `company_name` and customer-scoped by `customer_id` in `customer_portal_users`.

Stored portal access fields include:

- Portal user email
- Display name
- Status
- Visible loads
- Visible documents
- Visible invoices
- Visible tenders
- Visible tracking
- Notes

`GET /api/customers/:id` includes `portal_access` for the customer inspector. `GET /api/customers/:id/portal-access` returns portal users for direct review. `PUT /api/customers/:id/portal-access` replaces the customer portal access list with company scope, CSRF, idempotency, permission checks, stable validation errors, and audit evidence.

Portal access does not imply access to every customer record. Each user has explicit visibility flags for loads, documents, invoices, tenders, and tracking. Backend and frontend route contracts must keep these fields visible as access controls, not display-only metadata.

Every portal access mutation writes `customer_portal_access_update` audit evidence with before and after snapshots, changed visibility classes, actor, company, customer id, correlation id, and idempotency key. Rollback classification for `0169_customer_portal_access.sql` is recorded in `docs/migration-rollback-classification.md`.

This feature adds no IBM deployment route, external publication route, and no STLoads mutation path.
