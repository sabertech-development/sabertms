# Customers New Load Reference Integration

New Load customer reference integration connects customer setup data to `/loads/new` through the existing `GET /api/customers?q={query}&limit=8` lookup route and `POST /api/loadboard/loads` create route.

## Lookup And Defaults

Customer lookup rows carry the selected customer id, display name, email, credit state, setup blockers, data quality issues, and `load_defaults`. Selecting a customer stores `customer_id` and customer name in the draft, fills an empty customer contact from customer email, and applies customer load defaults only into empty draft fields.

Defaults hydrate mode, equipment type, reefer temperature range, required reference types, commodity, insurance requirements, and special instructions. Operator-entered customer contact, equipment, references, and special handling are preserved when a customer is selected or reselected.

## Required References

Customer load-default `reference_requirements` become `customer_required_reference_types` in the draft. New Load validation blocks submission with `missing_required_reference` until the required reference values are present, and the create payload sends normalized reference values to `POST /api/loadboard/loads`.

## Billing, Service, And Credit Setup

Customer lookup rows expose `setup_blockers`, `data_quality_issues`, `credit_status`, `credit_hold_reason`, `status_reason`, and `load_creation_blocked`. New Load converts production-blocking setup issues into `customer_load_creation_blocked` blockers and non-blocking credit or setup issues into `customer_setup_warning` warnings.

Backend create remains authoritative: `validate_create_load_references_for_company` verifies customer tenant scope, rejects missing customers with `customer_not_found`, rejects blocked customer setup with `customer_load_creation_blocked`, and enforces required customer reference rules with `missing_required_reference`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/customers-new-load-reference-check.ps1` after changing customer lookup rows, customer load defaults, New Load draft validation, required reference behavior, billing/service/credit setup state, or `POST /api/loadboard/loads` customer validation.

This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.
