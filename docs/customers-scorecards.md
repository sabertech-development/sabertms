# Customer Scorecards

Customer scorecards provide tenant-scoped operational performance snapshots for the Customers inspector. The data is stored in `customer_scorecards` by `backend/migrations/0172_customer_scorecards.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/scorecard`, and `PUT /api/customers/:id/scorecard`.

The scorecard calculation accepts operational counts and derives on-time pickup percentage, on-time delivery percentage, tender acceptance percentage, claim rate percentage, billing dispute rate percentage, margin percentage, shipment volume, and service SLA percentage. Count fields must be non-negative, numerator counts must not exceed denominator counts, and period start must not be after period end. Margin calculation requires positive revenue.

Financial scorecard fields are permission-gated. Margin input and display require customer rate field permission; users without that permission receive `margin_pct: null` and `financial_restricted: true`.

Mutations require customer update permission, company scope, CSRF `customers.v1`, idempotency, stable scorecard validation errors, and `customer_scorecard_update` audit evidence with before and after values. This feature adds no IBM deployment route, external publication route, or STLoads mutation path.

Run `scripts/customers-scorecards-check.ps1` after changing scorecard storage, calculation, inspector rendering, route documentation, or rollback classification.
