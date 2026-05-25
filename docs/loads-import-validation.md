# Loads Import Validation

Bulk intake must validate operator-supplied load rows before any load records are created. The validation endpoint is intentionally validation only.

## Routes

| Route | Purpose |
| --- | --- |
| `POST /api/loadboard/loads/import/validate` | Validate proposed bulk intake rows and return row-level errors. |
| `POST /api/loadboard/loads` | Single-load creation route; import validation does not call this route automatically. |
| `GET /api/loadboard/loads` | Read route used after a separate successful creation workflow refreshes the load list. |

## Access Control

`POST /api/loadboard/loads/import/validate` requires authentication, non-empty company scope, `loads.create` or compatible legacy load permission, the Loads write rate-limit bucket, and `x-sabertms-csrf: loads.v1`.

## Validation Rules

Each row must include:

- load number
- customer
- stops represented by origin and destination
- dates represented by pickup and delivery timestamps
- rates represented by a parseable non-negative rate
- required references with at least one non-empty reference value

Invalid rows return row-level errors with row number, field, and machine code. The response reports accepted count, rejected count, and the full error list.

## No Partial Loads

The route is validation only and must not create loads. Rows are either accepted for a later explicit creation flow or rejected with row-level errors. Failed validation must avoid partial loads, hidden inserts, and mixed creation state.

## Audit

Every validation attempt writes `search_audit_log` with route `POST /api/loadboard/loads/import/validate`, operation `load_import_validate`, company, actor, row count, accepted count, rejected count, error count, `created_count` set to `0`, and validation-only state.

Audit failures return `load_import_audit_failed`. Validation attempts must not silently bypass audit.

## Release Gate

Production release is blocked when import validation lacks company scope, CSRF, permission enforcement, row-level errors, no partial loads behavior, or audit evidence.
