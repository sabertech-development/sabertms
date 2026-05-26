# Tasks API Contract Versioning

## Version

The Tasks route family uses `tasks.v1` for the current production contract.

`tasks.v1` is an additive contract. Existing field names, response status codes, tenant-scope behavior, permission failures, CSRF behavior, idempotency behavior, rate-limit behavior, and machine-readable error codes must remain stable while v1 is supported.

STLoads remains the loadboard of record. Task contract versioning governs Saber TMS task workflow responses only and must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

## Versioned Responses

These responses include `contract_version: "tasks.v1"`:

- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`

`GET /api/tasks` also includes a `contract` metadata block with stable read models, mutation models, backward-compatible fields, and breaking-change rules. Detail, create, update, and comment-create responses keep the existing record fields at the top level and add `contract_version` as an optional additive field so older supported clients can continue reading the same payload shape.

## Read Models

`tasks.v1` read models:

- list
- detail
- comments
- activity
- export

The list model returns `tasks[]`, optional `next_cursor`, and contract metadata. The detail model returns a single task record. The comments model returns `task_id` and durable `comments[]`. The activity model returns `task_id` and `activity[]`, which may be empty until durable task activity storage is implemented. The export model is the compatibility CSV export at `GET /api/dashboard/export?section=tasks`.

## Mutation Models

`tasks.v1` mutation models:

- create
- update
- comment_create

Mutation responses keep the existing route, HTTP status, machine-code error behavior, idempotency replay behavior, audit behavior, tenant scope, and top-level record fields. New mutation metadata must be additive.

## Preserve Backward-Compatible Fields

Preserve backward-compatible fields while `tasks.v1` is supported.

Older supported clients may omit or ignore `contract_version` and `contract`. The frontend and route consumers must treat omitted `contract_version` as `tasks.v1` while v1 remains the only supported Tasks contract.

Backward-compatible optional fields:

- `contract_version`
- `contract`
- `next_cursor`
- `assigned_user_id`
- `entity_id`
- `due_at`
- `author_user_id`
- `author_email`
- `activity`

Backward-compatible required v1 field names:

- `tasks`
- `id`
- `company_name`
- `entity_type`
- `title`
- `status`
- `task_type`
- `created_at`
- `updated_at`
- `task_id`
- `comments`

## Breaking-Change Rules

Breaking-change rules require a new contract version and route documentation before deployment.

Breaking changes include:

- removing or renaming an existing v1 field
- changing the meaning or type of an existing v1 field
- changing success or failure status codes for an existing workflow
- removing an existing machine-readable error code without a compatibility bridge
- broadening tenant visibility
- weakening auth, permission, CSRF, idempotency, or rate-limit requirements
- changing task export columns without a compatibility bridge
- changing STLoads loadboard-of-record semantics

Allowed v1 changes:

- adding optional fields
- adding new enum/status values when old clients can ignore them
- adding nested optional sections
- adding warnings or metadata that old clients can ignore
- adding new routes while preserving existing route behavior

## Contract Tests

Backend contract tests verify `tasks.v1` appears on list, detail, create/update record wrappers, comments, comment create, activity, and the documented export contract.

Older supported response tests verify that the existing top-level task and comment fields remain readable when `contract_version` and `contract` are omitted.
