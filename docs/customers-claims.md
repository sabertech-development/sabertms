# Customer Claims

Customer claims provide a tenant-scoped workflow for tracking claim records from the Customers inspector. The data is stored in `customer_claims` by `backend/migrations/0174_customer_claims.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/claims`, and `PUT /api/customers/:id/claims`.

Claims link to the customer and can optionally link to a load, document, invoice, and task. Each claim tracks claim number, status, owner, amount, due date, cause, resolution, and notes. Claim numbers are required and unique within the customer. Supported statuses are `open`, `investigating`, `filed`, `carrier_review`, `customer_review`, `approved`, `denied`, `paid`, and `closed`.

Claim amount is financial. Amount input and display require customer invoice, billing, accounting, admin, or search accounting permission; users without that permission receive `amount: null` and `financial_restricted: true`.

Mutations require customer update permission, company scope, CSRF `customers.v1`, idempotency, stable claim validation errors, and `customer_claims_update` audit evidence with before and after values. This feature adds no IBM deployment route, external publication route, or STLoads mutation path.

Run `scripts/customers-claims-check.ps1` after changing claim storage, validation, inspector rendering, route documentation, or rollback classification.
