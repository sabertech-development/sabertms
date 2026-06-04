# Customer Load Defaults

Customer-specific load defaults let operations define the values that should prefill the New Load workflow when a customer is selected. Defaults are tenant-scoped and customer-scoped in `customer_load_defaults`.

Stored defaults include:

- Default mode
- Default equipment type
- Default commodity
- Temperature minimum and maximum in Fahrenheit
- Required reference types
- Insurance requirements
- Special instructions
- Override approval requirement

`GET /api/customers` includes `load_defaults` in customer lookup rows so New Load can apply defaults at selection time. `GET /api/customers/:id` includes the same defaults for the customer inspector. `GET /api/customers/:id/load-defaults` returns defaults for direct review, and `PUT /api/customers/:id/load-defaults` upserts defaults with company scope, CSRF, idempotency, permission checks, stable validation errors, and audit evidence.

New Load applies defaults only into empty operator fields. Existing operator-entered values are preserved, which allows authorized users to override defaults before creating the load. Commodity, insurance, and special instructions are placed into the existing special handling field as labeled lines until New Load has dedicated commodity and insurance fields.

Every default change writes `customer_load_defaults_update` audit evidence with before and after snapshots, changed fields, actor, company, customer id, correlation id, and idempotency key. Rollback classification for `0168_customer_load_defaults.sql` is recorded in `docs/migration-rollback-classification.md`.

This feature adds no IBM deployment route, external publication route, and no STLoads mutation path.
