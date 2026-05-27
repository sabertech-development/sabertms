# Load Boards STLoads backfill import

The STLoads backfill import workflow stages historical STLoads records into Saber TMS evidence without making Saber the STLoads source of truth.

Route:

- `POST /api/loadboard/stloads/backfill/import`

Backend contract:

- `import_stloads_backfill_records`
- `StloadsBackfillImportRequest`
- `StloadsBackfillImportAction`
- `StloadsBackfillImportResponse`
- `load_board_stloads_backfill_import_plan(`
- `load_board_stloads_backfill_import_audit_payload(`
- `stloads_backfill_linked`
- `stloads_backfill_reconciled`
- `stloads_backfill_external_only`
- `external_only`
- `permission: LOADS_ADMIN`
- `legacy_permissions: &["search.admin"]`

Actions:

- `link`: connect an existing STLoads record to a known Saber load.
- `reconcile`: record that a known Saber load was reconciled against a historical STLoads record.
- `external_only`: preserve a STLoads record as historical external board evidence when no Saber load exists.

The route requires authentication, company scope, `loads.admin` or legacy `search.admin`, `x-sabertms-csrf: loads.v1`, idempotency, and the Loads bulk rate-limit bucket. It writes local Saber evidence and sanitized `search_audit_log` metadata only. It does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records.

Duplicate checks, missing-link checks, unsupported status checks, missing carrier/customer checks, and stale-record checks are handled by the separate validation task before production import execution.
