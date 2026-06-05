# Customer Invoice Disputes

Customer invoice disputes provide a tenant-scoped workflow for tracking disputed invoices from the Customers inspector. The data is stored in `customer_invoice_disputes` by `backend/migrations/0176_customer_invoice_disputes.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/invoice-disputes`, and `PUT /api/customers/:id/invoice-disputes`.

Disputes link to the customer and can optionally link to an invoice and task. Each dispute tracks dispute number, dispute reason, owner, amount, status, due date, required document types, resolution, and notes. Dispute numbers and reasons are required, and dispute numbers are unique within the customer. Supported statuses are `open`, `researching`, `waiting_documents`, `submitted`, `customer_review`, `approved`, `denied`, `resolved`, and `closed`.

Dispute amount is financial. Amount input and display require customer invoice, billing, accounting, admin, or search accounting permission; users without that permission receive `amount: null` and `financial_restricted: true`.

Mutations require customer update permission, company scope, CSRF `customers.v1`, idempotency, stable invoice dispute validation errors, and `customer_invoice_disputes_update` audit evidence with before and after values. This feature adds no IBM deployment route, external publication route, or STLoads mutation path.

Run `scripts/customers-invoice-disputes-check.ps1` after changing invoice dispute storage, validation, inspector rendering, route documentation, or rollback classification.
