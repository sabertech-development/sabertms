# Customer Carrier Insurance Requirements

Customer carrier insurance requirements are stored per customer in
`customer_carrier_insurance_requirements`. They define the coverage a carrier must
hold before that carrier can be assigned to a customer load when assignment
validation is enabled.

## Storage

Each requirement is tenant scoped by `company_name` and `customer_id`, with one
row per normalized coverage type. Supported coverage types are
`auto_liability`, `cargo`, `general_liability`, `trailer_interchange`,
`workers_comp`, `hazmat`, and `custom`.

Rows store the minimum coverage amount, currency, required state,
`validate_before_assignment`, effective date, expiration date, blocker message,
and notes. The migration enforces unique customer coverage types, non-negative
minimum amounts, and valid effective/expiration date ranges.

## Routes

`GET /api/customers/:id/carrier-insurance-requirements` returns the customer's
carrier insurance requirements.

`PUT /api/customers/:id/carrier-insurance-requirements` replaces the customer
requirement set with CSRF, idempotency, tenant scope, validation, and customer
audit evidence.

Stable validation errors include
`missing_customer_carrier_insurance_coverage_type`,
`invalid_customer_carrier_insurance_coverage_type`,
`invalid_customer_carrier_insurance_amount`,
`invalid_customer_carrier_insurance_date_range`,
`duplicate_customer_carrier_insurance_requirement`, and
`too_many_customer_carrier_insurance_requirements`.

## Loads Integration

Requirements with `required = true` and `validate_before_assignment = true` are
eligible to block carrier assignment while their effective date window is active.
The customer backend exposes `customer_carrier_insurance_assignment_blockers` for
turning carrier coverage evidence into operator-facing blocker messages.

Loads surfaces those blockers through carrier assignment compliance state:
dispatch-ready loads must have eligible carrier compliance, and failed
compliance records `carrier_insurance_blocker_source` as
`customer_carrier_insurance_requirements` in the load carrier assignment event
data.

## Audit

PUT writes `customer_carrier_insurance_requirements_update` audit events with
before and after snapshots, coverage types, changed fields, idempotency key,
correlation id, and the count of requirements that can block assignment.
