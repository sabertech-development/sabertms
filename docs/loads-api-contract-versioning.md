# Loads API Contract Versioning

## Version

The Loads route family uses `loads.v1` for the current production contract.

`loads.v1` is an additive contract. Existing field names, response status codes, tenant-scope behavior, permission failures, CSRF behavior, and machine-readable error codes must remain stable while v1 is supported.

## Versioned Responses

These responses include `contract_version: "loads.v1"`:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events?category={category}`
- `GET /api/loadboard/loads/:id/documents`
- `POST /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/rate-confirmation`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`

The list response also includes a `contract` metadata block with stable read models, mutation models, backward-compatible field names, and breaking-change rules.

## Read Models

`loads.v1` read models:

- list
- detail
- events
- documents
- accounting
- tracking
- stloads

Accounting, tracking, and STLoads state are present in list and detail read models even when a future dedicated route also serves those sections. Accounting and profitability fields remain permission-gated.

## Mutation Models

`loads.v1` mutation models:

- create
- status_update
- tracking_event
- document_mutation
- stloads_push
- stloads_status_webhook

Mutation responses keep the existing route, status, id, and machine-code behavior. New mutation metadata must be additive.

## Backward Compatibility

Older supported clients may omit `contract_version`, `contract`, `section_errors`, `next_cursor`, and nested optional detail-section arrays. The frontend must treat omitted `contract_version` as `loads.v1` while v1 remains the only supported Loads contract.

Backward-compatible optional fields:

- `contract_version`
- `contract`
- `section_errors`
- `next_cursor`
- `stops`
- `carrier_assignments`
- `tracking_events`
- `document_records`
- `accounting_records`
- `stloads_records`

## Breaking-Change Rules

Breaking changes require a new contract version and route documentation before deployment.

Breaking changes include:

- removing or renaming an existing v1 field
- changing the meaning or type of an existing v1 field
- changing success or failure status codes for an existing workflow
- removing an existing machine-readable error code without a compatibility bridge
- broadening tenant visibility
- weakening auth, permission, or CSRF requirements
- changing STLoads handoff semantics in a way that can duplicate external side effects

Allowed v1 changes:

- adding optional fields
- adding new enum/status values when old clients can ignore them
- adding nested optional sections
- adding warnings or metadata that old clients can ignore
- adding new routes while preserving existing route behavior

## Contract Tests

Backend tests verify `loads.v1` appears on list, detail, events, documents, tracking, accounting/rate-confirmation, STLoads push, and STLoads webhook response contracts.

Frontend tests verify v1 responses deserialize and older supported responses with omitted optional contract fields still load without breaking the Loads table.
