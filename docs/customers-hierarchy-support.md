# Customers Hierarchy Support

Customers hierarchy support stores company-scoped relationships for parent accounts, child accounts, divisions, bill-to customers, and shipper relationships. This adds no IBM deployment route, external publication route, or STLoads mutation path.

## Data Contract

- Storage table: `customer_hierarchy_relationships`.
- Migration: `backend/migrations/0167_customer_hierarchy_support.sql`.
- Relationship types: `parent_account`, `child_account`, `division`, `bill_to`, and `shipper`.
- Required fields: `company_name`, `customer_id`, `related_customer_id`, `relationship_type`, active state, timestamps, and optional `relationship_label`.
- Same-company scope is mandatory for every hierarchy read and write.
- Self relationships are rejected.
- Circular parent-child-division relationships are rejected by `prevent_customer_hierarchy_cycle`.

## Inspector Contract

- `GET /api/customers/:id` returns `hierarchy`.
- The Customers inspector shows a `Hierarchy` section after contacts and locations.
- The hierarchy section renders parent accounts, child accounts, divisions, bill-to customers, and shipper relationships.
- Rows show relationship label, related customer name, optional label, and active state.
- Missing hierarchy data renders a true empty table, not placeholder rows.

## Validation Contract

- Parent account, child account, and division edges participate in circular relationship validation.
- Bill-to customers and shipper relationships are same-company relationship links, but they do not create parent-child ancestry.
- Frontend validation uses `customer_hierarchy_would_create_cycle`.
- Database validation uses `customer_hierarchy_cycle_guard`.
- Circular attempts must return stable evidence with `customer_hierarchy_cycle_detected` or `invalid_customer_hierarchy`.

## Release Evidence

Before production release, evidence must show:

- Parent accounts render in the customer inspector.
- Child accounts render in the customer inspector.
- Divisions render in the customer inspector.
- Bill-to customers render in the customer inspector.
- Shipper relationships render in the customer inspector.
- A circular parent-child relationship is blocked.
- A cross-company hierarchy relationship is blocked.
- Route documentation and acceptance criteria include hierarchy coverage.

Run `scripts/customers-hierarchy-support-check.ps1` before signoff.
