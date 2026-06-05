# Customer Legacy Migration Plan

This plan defines how legacy customer records are mapped, validated, reported, and either migrated or corrected before Customers production release. It adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.

## Field Mapping

| Legacy field | Target table | Target field | Validation | Exception code |
| --- | --- | --- | --- | --- |
| `legacy_customer_id` | `customer_external_identifiers` | `identifier_type=legacy_import` | Required for migrated rows and company-unique with source system. | `invalid_customer_legacy_external_id` |
| `customer_name` | `customers` | `legal_name`, `name` | Required and normalized for duplicate customer detection. | `missing_customer_name` |
| `dba_name` | `customers` | `dba_name` | Optional, but normalized as a duplicate signal. | `duplicate_customer_name` |
| `account_owner` | `customers` | `account_owner` | Required when production account ownership is known. | `missing_customer_account_owner` |
| `primary_contact_name`, `primary_contact_email`, `primary_contact_phone` | `contacts` | Customer contact fields with `entity_type=customer` | Missing contacts produce a blocker exception. | `missing_customer_contact` |
| `billing_terms`, `billing_contact`, `billing_address` | `customer_billing_rules` | Payment terms, invoice delivery, billing contact, invoice and accessorial rules | Invalid billing rules produce a blocker exception. | `invalid_customer_billing_rule` |
| `facility_name`, `facility_address`, `facility_timezone` | `locations` | Customer-linked location profile | Missing or invalid locations produce a blocker exception. | `missing_customer_location` |
| `service_level`, `check_call_frequency`, `document_turnaround` | `customer_service_rules` | Service and Tracking SLA rule fields | Invalid service rules produce a blocker exception. | `invalid_customer_service_rule` |
| `tender_method`, `response_sla`, `required_references` | `customer_tender_rules` | Tender method, response SLA, references | Invalid tender rules produce a blocker exception. | `invalid_customer_tender_rule` |
| `required_documents` | `customer_document_requirements` | Required document types and closeout blocking | Invalid document rules produce a blocker exception. | `invalid_customer_document_requirement` |

## Validation Gates

Validation is mandatory before import execution. Dry runs must report `created_count=0` and preserve a `migration_run_id`.

| Rule | Source | Stable error | Exception report field |
| --- | --- | --- | --- |
| Duplicate customers | Normalized legal name, DBA, billing address, and legacy external id | `duplicate_customer_name` | `duplicate_customer_candidates` |
| Missing contacts | Primary and billing contact fields | `missing_customer_contact` | `missing_contact_rows` |
| Missing locations | Facility name, address, city, state, postal code, country, timezone | `missing_customer_location` | `missing_location_rows` |
| Invalid billing rules | Payment terms, invoice delivery, billing contact, accessorial rules | `invalid_customer_billing_rule` | `invalid_billing_rule_rows` |
| Invalid external ids | Legacy customer id, CRM id, accounting id, EDI partner id | `invalid_customer_legacy_external_id` | `invalid_external_id_rows` |

## Migration Exception Report

The migration exception report must include `migration_run_id`, source snapshot id, source row number, legacy customer id, proposed customer id when known, exception code, exception severity, mapped target table, mapped target field, duplicate candidate ids, missing field names, remediation owner, due date, status, and forward-fix or rollback decision.

Blocker exceptions stop import execution. Non-blocker warnings may continue only when the data steward signs the exception report and the post-import smoke plan covers the affected records.

## Rollback Or Forward-Fix Path

1. Run validation-only dry run and preserve the source snapshot, row counts, accepted count, rejected count, exception report, and `created_count=0`.
2. Stop customer import execution when duplicate customers, missing contacts, missing locations, invalid billing rules, or invalid external ids remain unresolved.
3. Prefer forward-fix for isolated row corrections by using approved customer routes with CSRF, idempotency, company scope, and audit evidence.
4. Use rollback only when imported records are unsafe to correct in place. Restore from the approved pre-migration snapshot, verify customer list/detail, contacts, locations, billing rules, external identifiers, imports, exports, and audit records, then rerun validation.
5. Record the rollback or forward-fix decision, owner, timestamps, affected customer ids, external ids, post-fix exception report, and smoke evidence before production signoff.

## Production Signoff

Release remains blocked until `scripts/customers-legacy-migration-plan-check.ps1` passes and the exception report has no blocker rows.
