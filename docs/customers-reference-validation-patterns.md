# Customer reference validation patterns

Customer reference validation patterns store required reference names, regex
patterns, length rules, uniqueness rules, and effective dates for each
customer. Records are stored in `customer_reference_validation_patterns` and
returned as `reference_validation_patterns` on the customer detail response.

`GET /api/customers/:id/reference-validation-patterns` returns the configured
rules. `PUT /api/customers/:id/reference-validation-patterns` replaces the rule
set with `reference_name`, optional `regex_pattern`, `min_length`,
`max_length`, `unique_per_load`, New Load applicability, tender intake
applicability, effective dates, operator-facing validation errors, and notes.

New Load and tender intake validation use
`validate_customer_references_for_new_load` and
`validate_customer_references_for_tender_intake`. The helpers return
`customer_reference_validation_errors` with stable codes such as
`missing_required_reference`, `reference_length_invalid`,
`reference_pattern_invalid`, and `duplicate_reference_value`.

Pattern updates write `customer_reference_validation_patterns_update` audit
evidence with before/after patterns, required reference names, regex patterns,
length rules, uniqueness rules, effective dates, New Load and tender intake
coverage, idempotency key, and correlation id.
