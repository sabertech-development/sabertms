# Loads Import Validation

Bulk intake must validate operator-supplied load rows before any load records are created. The validation endpoint is intentionally validation only.

## Routes

| Route | Purpose |
| --- | --- |
| `POST /api/loadboard/loads/import/validate` | Validate proposed bulk intake rows and return row-level errors. |
| `POST /api/loadboard/loads/import/validate/error-report` | Validate the same proposed rows and return a sanitized CSV error report for download. |
| `POST /api/loadboard/loads` | Single-load creation route; import validation does not call this route automatically. |
| `GET /api/loadboard/loads` | Read route used after a separate successful creation workflow refreshes the load list. |

## Access Control

`POST /api/loadboard/loads/import/validate` and `POST /api/loadboard/loads/import/validate/error-report` require authentication, non-empty company scope, `loads.create` or compatible legacy load permission, the Loads write rate-limit bucket, and `x-sabertms-csrf: loads.v1`.

## Validation Rules

Each row must include:

- load number
- customer
- stops represented by origin and destination
- dates represented by pickup and delivery timestamps
- rates represented by a parseable non-negative rate
- required references with at least one non-empty reference value

Invalid rows return row-level errors with row number, field, and machine code. The response reports accepted count, rejected count, warnings, validation-only state, `created_count: 0`, `partial_create_prevented: true`, rollback plan, source lineage, supported sources for CSV/API/template/tender intake, idempotency state, operator messages, downloadable error-report route, and sanitized rejected evidence.

## No Partial Loads

The routes are validation only and must not create loads. Rows are either accepted for a later explicit creation flow or rejected with row-level errors. Failed validation must avoid partial loads, hidden inserts, and mixed creation state. Rejected evidence keeps row numbers, validation codes, and source lineage only; raw payload values, credentials, tokens, provider bodies, and private notes must not be echoed into operator messages or CSV reports.

## Audit

Every validation attempt writes `search_audit_log` with route `POST /api/loadboard/loads/import/validate`, operation `load_import_validate`, company, actor, row count, accepted count, rejected count, error count, warning count, `created_count` set to `0`, validation-only state, partial-create prevention, rollback plan, source lineage, supported sources, idempotency state, and error-report route. Error report downloads write route `POST /api/loadboard/loads/import/validate/error-report` with operation `load_import_error_report`.

Audit failures return `load_import_audit_failed` or `load_import_error_report_audit_failed`. Validation attempts must not silently bypass audit.

## Release Gate

Production release is blocked when import validation lacks company scope, CSRF, permission enforcement, row-level errors, no partial loads behavior, or audit evidence.
