# Loads CSV Export

Loads CSV export uses the existing authenticated route `GET /api/loadboard/loads/export`. It exports the current filtered load list and supports selected-load exports through `selected_ids`.

## Routes

| Route | Purpose |
| --- | --- |
| `GET /api/loadboard/loads` | Source list behavior and filter contract mirrored by export. |
| `GET /api/loadboard/loads/export` | CSV export endpoint for the current filtered load list. |
| `POST /api/loadboard/loads/bulk` | Bulk export operation returns an `export_url` for `GET /api/loadboard/loads/export?selected_ids=...`. |

## Access Control

The export route requires authentication, non-empty company scope, and `loads.export`, `search.export`, or admin-equivalent permission. Company scope is mandatory; exports must never broaden to another tenant when filters are blank or selected ids are supplied.

Operators without export permission must not see the export control in the Loads UI. Backend permission checks remain authoritative.

## Filter Contract

`GET /api/loadboard/loads/export` applies the same production filters as the table route:

- text search
- status
- date range
- customer
- carrier
- owner
- origin
- destination
- pickup window
- delivery window
- document state
- tracking state
- accounting state
- STLoads state
- sort
- `selected_ids`

The export output must represent the filtered load list, not a separate query model. Bulk export must pass selected ids through the query string and the backend must validate every id.

## Limits And Safety

Exports are capped by `LOADS_EXPORT_MAX_ROWS`. The route uses the export rate-limit bucket before database work. Export responses use a safe filename and `text/csv` output. CSV escaping is required for commas, quotes, line breaks, formula-like values, and operator-entered text.

Allowed CSV headers are:

`Load`, `Status`, `Customer`, `Origin`, `Destination`, `Pickup`, `Delivery`, `Carrier`, `Driver`, `Rate`, `Margin`, `Docs`, `Track`, `Board`, `Updated`, `Owner`.

The export must use allowlisted CSV headers only. It must include no internal ids, no location ids, no assigned user ids, no internal notes, and no secret-bearing fields.

## Audit

Every successful export writes `search_audit_log` with route `GET /api/loadboard/loads/export`, operation `export`, actor, company, filters, sort, selected count when present, `max_rows`, result count, duration, and correlation id when supplied.

Audit failures return `load_export_audit_failed`. Exports must not silently bypass audit.

## Load Boards Export Contract Tests

Load Boards export contract tests verify permission checks, filters, redaction, row limits, and audit log creation for `GET /api/loadboard/loads/export`.

The tests cover:

- `loads.export` and legacy `search.export` permission acceptance.
- Denial when a user only has read permission.
- Filter binding for search, status, date range, customer, carrier, owner, lane, pickup, delivery, document, tracking, accounting, STLoads state, references, archive scope, and selected ids.
- `LOADS_EXPORT_MAX_ROWS` enforcement through the backend query limit and audit metadata.
- Profitability redaction for users without accounting or financial permission.
- Allowlisted CSV headers only, with restricted ids, internal notes, credentials, tokens, cookies, authorization values, and API keys excluded.
- `search_audit_log` evidence with route, operation, company, selected count, filters, row count, duration, and correlation id.

## Release Gate

Production release is blocked when export permission, company scope, row cap, safe filename, CSV escaping, allowlisted headers, selected id validation, or audit evidence is missing.
