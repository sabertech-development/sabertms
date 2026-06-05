# Customer Carrier Compliance Requirements

Customer carrier compliance requirements are customer-owned rules that determine
which carriers can be assigned to a customer's loads. They complement carrier
insurance requirements by covering onboarding, safety, document, equipment, and
certification controls.

## Storage

Requirements are stored in `customer_carrier_compliance_requirements` and scoped
by `company_name` and `customer_id`. Each customer can have one requirement for a
normalized `requirement_type` and `requirement_key` pair.

Supported requirement types are `onboarding`, `safety`, `document`, `equipment`,
and `certification`. Rows store required state, assignment blocking state,
optional carrier and document links, equipment type, certification type,
effective windows, override state, override reason, blocker message, and notes.

## Routes

`GET /api/customers/:id/carrier-compliance-requirements` returns the customer
carrier compliance requirement set.

`PUT /api/customers/:id/carrier-compliance-requirements` replaces the requirement
set with customer update permission, CSRF, idempotency, tenant scope, validation,
and audit evidence.

Stable validation errors include
`missing_customer_carrier_compliance_requirement_type`,
`invalid_customer_carrier_compliance_requirement_type`,
`missing_customer_carrier_compliance_requirement_key`,
`missing_customer_carrier_compliance_requirement_label`,
`duplicate_customer_carrier_compliance_requirement`,
`too_many_customer_carrier_compliance_requirements`,
`invalid_customer_carrier_compliance_date_range`, and
`missing_customer_carrier_compliance_override_reason`.

## Assignment Blockers

Required requirements with `block_assignment = true` can block carrier assignment
while their effective date window is active. The customer backend exposes
`customer_carrier_compliance_assignment_blockers` to convert missing compliance
evidence into blockers that retain the requirement id, requirement key, carrier
id, document id, and operator-facing blocker message.

Loads surfaces failed or missing customer-specific carrier compliance through
carrier assignment event data with `carrier_compliance_blocker_source` set to
`customer_carrier_compliance_requirements`.

## Audit

PUT writes `customer_carrier_compliance_requirements_update` audit events with
before and after snapshots, requirement keys, assignment blocker counts, override
counts, carrier link counts, document link counts, idempotency key, and
correlation id.
