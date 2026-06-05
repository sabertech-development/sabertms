# Customers Global Search Integration

Customers are integrated into the global Search tab through the existing `/search` browser route and `GET /api/search` API with `scope=customers` or `scope=network`.

## Search Fields

The customer provider searches the company-scoped `customers` row by customer name, legal name, DBA, status, external reference, email, phone, and account owner. It also searches active customer contacts by contact name, email, phone, and role; customer locations by name, city, state, and postal code; and `customer_external_identifiers` by identifier value, display label, and identifier type.

## Result Contract

Customer results use `result_type=customer`, `source=saber_tms`, `href=/customers/:id`, and an `Open` action that links to `/customers/:id`. Matched fields can include Customer, Legal Name, DBA, Account Owner, Status, External Ref, Primary Contact, City, State, Email, Phone, and External Identifier. External identifier values are not echoed into the result; the match is surfaced as `Matched external identifier` so restricted identifiers remain permission-gated.

## Permissions And Tenant Scope

The Customers and Network scopes require `search.read` plus `search.network`. Backend provider SQL binds the authenticated session company and constrains customer, contact, location, and external identifier matches by company scope. The `/search` frontend disables Customers scope controls for users without network search permission, and backend authorization remains authoritative.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/customers-global-search-check.ps1` after changing the customer search provider, `/search` scope controls, route documentation, or customer search permission/redaction behavior.

This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.
