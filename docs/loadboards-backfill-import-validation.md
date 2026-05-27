# Load Boards STLoads backfill import validation

The STLoads backfill import validation route checks historical STLoads records before an operator imports evidence into Saber TMS.

Route:

- `POST /api/loadboard/stloads/backfill/import/validate`

Backend contract:

- `validate_stloads_backfill_import_records`
- `StloadsBackfillImportValidationResponse`
- `StloadsBackfillImportValidationError`
- `validate_stloads_backfill_import_records_for_request(`
- `load_board_stloads_backfill_validation_audit_payload(`
- `validation_only`
- `created_count`
- `permission: LOADS_ADMIN`
- `legacy_permissions: &["search.admin"]`

Validation errors:

- `duplicate_remote_record_id`
- `duplicate_saber_load_link`
- `missing_saber_load_link`
- `unsupported_stloads_status`
- `missing_carrier_data`
- `missing_customer_data`
- `stale_stloads_record`

The route is validation-only. It returns row-level errors, sets `created_count` to `0`, writes sanitized audit evidence, and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records.

STLoads remains the load board of record. This workflow only decides whether historical STLoads records are safe to link, reconcile, or mark external-only in Saber.
