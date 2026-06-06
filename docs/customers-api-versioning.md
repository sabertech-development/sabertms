# Customer API Versioning

Customer API response contracts are versioned as `customers.v1`. Core JSON responses for `GET /api/customers`, `GET /api/customers/:id`, `POST /api/customers`, and `PATCH /api/customers/:id` include additive metadata fields:

- `contract_version`: `customers.v1`
- `contract`: supported fields, deprecated fields, and backward compatibility rules

## Supported Fields

Supported fields include `customer`, `customers`, `contacts`, `locations`, `billing_rules`, `service_rules`, `tender_rules`, `contracts`, `activity`, `task_summary`, `risk_summary`, `data_quality_issues`, `contract_version`, and `contract`.

## Deprecated Fields

Deprecated fields remain readable in `customers.v1` for backward compatibility. `risk_flags` is deprecated in favor of structured risk fields, but it must not be removed from active v1 integrations.

## Backward Compatibility

Older supported clients may omit `contract_version` and must be treated as `customers.v1` while v1 is the only supported Customers contract. new nullable fields may be added. Existing fields must not be removed, renamed, or change meaning within `customers.v1`.

Breaking changes require a new contract version, route documentation updates, active integration review, and contract tests before rollout. The rule for v1 is: do not remove or rename existing fields within customers.v1.

## Contract Tests

Backend contract tests verify `CUSTOMER_API_CONTRACT_VERSION`, `CustomerApiContractMetadata`, supported fields, deprecated fields, and backward compatibility rules. Frontend contract tests verify explicit `contract_version` metadata and older supported clients that omit version metadata.

This feature changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, IBM deployment route, build step, commit step, or push step.
