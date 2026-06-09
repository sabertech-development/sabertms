# Assets Reservations

Assets reservations reserve company-scoped equipment for future loads, customers, drivers, carriers, or maintenance windows. The feature is additive and is backed by `backend/migrations/0305_asset_reservations.sql`.

## Data Contract

Reservations are stored in `asset_reservations` with `company_name`, `asset_id`, `reserved_for_type`, `reserved_for_id`, `reserved_for_label`, `starts_at`, `ends_at`, `status`, `reason`, notes, creator/updater metadata, and timestamps. Supported target types are `load`, `customer`, `driver`, `carrier`, and `maintenance`. Supported lifecycle statuses are `active`, `held`, `cancelled`, `completed`, and `expired`.

Active and held reservations block overlapping active or held reservations for the same Asset. Reservation windows must have `ends_at` after `starts_at`. Active reservations link to availability by marking the Asset unavailable and surfacing reservation state in the directory and inspector.

## API And Inspector Contract

`GET /api/assets/:id` returns the selected Asset detail with a `reservations` array and directory reservation summary fields. `GET /api/assets/:id/reservations` lists reservation lifecycle rows for the selected Asset. `POST /api/assets/:id/reservations` creates a reservation after conflict validation. `PATCH /api/assets/:id/reservations/:reservation_id` updates target, window, status, reason, or notes.

The Assets inspector shows a `Reservations` section after `Yard`. The section displays active reservation count plus target, window, and status for recent reservations. Missing reservations render `No reservations` and no placeholder demo rows.

Browser route coverage includes `/assets`, `/assets?selected_id={asset_id}`, `/assets/:asset_id/audit`, and `/assets/:asset_id/setup-completeness`. API route coverage includes `GET /api/assets/:id`, `GET /api/assets/:id/reservations`, `POST /api/assets/:id/reservations`, and `PATCH /api/assets/:id/reservations/:reservation_id`.

## Validation And Errors

`validate_asset_reservation_create_request` and `validate_asset_reservation_update_request` normalize target type and status, require valid RFC3339 start/end timestamps, require end after start, and preserve lifecycle updates for cancellation, completion, and expiration. `asset_reservation_conflict_exists` prevents overlapping active or held reservations.

Stable error codes include `invalid_asset_reservation_target_type`, `invalid_asset_reservation_status`, `asset_reservation_start_required`, `asset_reservation_end_required`, `invalid_asset_reservation_start`, `invalid_asset_reservation_end`, `asset_reservation_end_before_start`, `asset_reservation_conflict`, `asset_reservation_query_failed`, `asset_reservation_create_failed`, `asset_reservation_update_failed`, and `asset_reservation_audit_failed`.

## Audit

Audit reservation lifecycle through `asset_reservation_audit_event` with operations `asset_reservation_created` and `asset_reservation_updated`, routes `POST /api/assets/:id/reservations` and `PATCH /api/assets/:id/reservations/:reservation_id`, record type `asset`, changed fields for `asset_reservation`, target, window, and status, before/after reservation snapshots, before/after availability snapshots, redaction metadata, and optional reason.

## Release Evidence

- Confirm migration `backend/migrations/0305_asset_reservations.sql` is classified in `docs/migration-rollback-classification.md` and hashed in `docs/migration-manifest.sha256`.
- Run `scripts/assets-reservations-check.ps1`.
- Confirm the route inventory in `apiroutes.md` lists reservation routes.
- Confirm inspector and directory evidence covers reservation state, overlapping conflict rejection, and Audit reservation lifecycle.
