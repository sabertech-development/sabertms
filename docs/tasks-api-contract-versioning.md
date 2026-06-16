# Tasks API Contract Versioning

## Version

The Tasks route family uses `tasks.v1` for the current production contract.

`tasks.v1` is an additive contract. Existing field names, response status codes, tenant-scope behavior, permission failures, CSRF behavior, idempotency behavior, rate-limit behavior, and machine-readable error codes must remain stable while v1 is supported.

STLoads remains the loadboard of record. Task contract versioning governs Saber TMS task workflow responses only and must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

## Versioned Responses

These responses include `contract_version: "tasks.v1"`:

- `GET /api/tasks/contract`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`

`GET /api/tasks/contract` returns the standalone Tasks contract inventory for route consumers. `GET /api/tasks` also includes a `contract` metadata block with stable read models, mutation models, request models, response envelopes, required fields, optional fields, deprecated fields, backward-compatible fields, stable error codes, pagination, sorting, filtering, idempotency, correlation IDs, and breaking-change rules. Detail, create, update, and comment-create responses keep the existing record fields at the top level and add `contract_version` as an optional additive field so older supported clients can continue reading the same payload shape.

Supported clients:

- Tasks
- Command Center
- Dashboard
- Search
- Loads
- Tracking
- Documents
- EDI/Tenders
- Load Boards
- LTL
- Accounting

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

## Request Models And Response Envelopes

Versioned request models include `TaskListQuery`, `CreateTaskRequest`, `UpdateTaskRequest`, `TaskMutationUndoRequest`, `TaskCommentRequest`, `TaskAttachmentRequest`, `TaskBulkReviewRequest`, and `TaskImportRequest`.

Versioned response envelopes include `TaskListResponse`, `VersionedTaskRecordResponse`, `TaskValidationErrorResponse`, `TaskStaleWriteConflictResponse`, `TaskCommentListResponse`, `VersionedTaskCommentResponse`, `TaskActivityResponse`, `TaskBulkReviewResponse`, and `TaskContractResponse`.

## Required, Optional, And Deprecated Fields

Required fields in task record responses include `contract_version`, `id`, `company_name`, `entity_type`, `title`, `status`, `task_type`, `created_at`, and `updated_at`.

Optional fields include `contract`, `next_cursor`, `entity_id`, `queue`, `assigned_user_id`, `due_at`, `mutation_feedback`, and `correlation_id`.

Deprecated fields and compatibility paths remain readable until a new contract version ships. Current deprecated compatibility includes the legacy `search.read` alias for task read-only access and dashboard task compatibility responses that do not carry full contract metadata.

## Errors, Pagination, Sorting, Filtering, Idempotency, And Correlation IDs

Stable error codes include `authentication_required`, `missing_company_scope`, `forbidden`, `not_found`, `database_unconfigured`, `task_validation_failed`, `task_csrf_required`, `task_idempotency_required`, `task_idempotency_conflict`, `task_idempotency_in_progress`, `stale_task_update_conflict`, and `rate_limited`.

Pagination uses `limit` values from 1 through 100, treats cursor values as opaque to clients, and omits or nulls `next_cursor` when no next page is available.

Sorting defaults to `updated_desc`; unknown sort tokens are rejected; new sort tokens must be additive.

Filtering is optional and additive. Unknown enum filter values are rejected with stable error codes, and omitted filters always preserve authenticated company scope.

Mutations require `idempotency-key`. The same route, key, and body replay the stored response. The same route and key with a different body returns `task_idempotency_conflict`.

Routes accept `x-correlation-id` when supplied. Conflict error envelopes return `correlation_id` when supplied, and audit/outbox payloads preserve a sanitized correlation id.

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
