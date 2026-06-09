# Assets Yard Management

Assets yard management tracks yard, parking spot, check-in time, check-out time, yard move status, and yard notes for each company-scoped Asset. The feature is additive and is backed by `backend/migrations/0304_asset_yard_management.sql`.

## Data Contract

Yard state rows are stored in `asset_yard_states` with `company_name`, `asset_id`, `yard`, `parking_spot`, `checked_in_at`, `checked_out_at`, `move_status`, `yard_notes`, active state, creator/updater metadata, and timestamps. Supported `move_status` values are `checked_in`, `moving`, `spotted`, `checked_out`, and `departed`.

Only one active yard state is allowed per Asset. Updating yard state deactivates the previous active row, inserts a new active row, updates the base Asset `yard`, sets current location to the yard and parking spot, marks `location_confidence` as `yard`, and links yard state to availability by making checked-in, moving, and spotted assets unavailable with `availability_status` set to `yard`.

## API And Inspector Contract

`GET /api/assets/:id` returns the selected Asset detail with a `yard_state` object. `GET /api/assets/:id/yard` returns only the yard state payload for the selected Asset. `PUT /api/assets/:id/yard` records a yard move or spot change after validation.

The Assets inspector shows a `Yard` section after `Hierarchy`. The section displays yard, parking spot, move status, check-in time, check-out time, yard notes, and availability state. Missing yard state renders `No yard state` and no placeholder demo rows.

Browser route coverage includes `/assets`, `/assets?selected_id={asset_id}`, `/assets/:asset_id/audit`, and `/assets/:asset_id/setup-completeness`. API route coverage includes `GET /api/assets/:id`, `GET /api/assets/:id/yard`, and `PUT /api/assets/:id/yard`.

## Validation And Errors

`validate_asset_yard_state_update_request` requires a yard, normalizes move status, truncates oversized free-text fields, and rejects check-out timestamps when no check-in timestamp is present.

Stable error codes include `asset_yard_required`, `invalid_asset_yard_move_status`, `asset_yard_checkout_requires_checkin`, `asset_yard_state_query_failed`, `asset_yard_state_update_failed`, and `asset_yard_state_audit_failed`.

## Audit

Audit yard moves through `asset_yard_state_audit_event` with operation `asset_yard_move`, route `PUT /api/assets/:id/yard`, record type `asset`, changed fields for `asset_yard_state`, `yard`, `parking_spot`, and `move_status`, before/after yard state snapshots, before/after availability snapshots, redaction metadata, and optional reason. Yard moves also use the existing `asset_audit_events` and `search_audit_log` evidence paths.

## Release Evidence

- Confirm migration `backend/migrations/0304_asset_yard_management.sql` is classified in `docs/migration-rollback-classification.md` and hashed in `docs/migration-manifest.sha256`.
- Run `scripts/assets-yard-management-check.ps1`.
- Confirm the route inventory in `apiroutes.md` lists `GET /api/assets/:id/yard` and `PUT /api/assets/:id/yard`.
- Confirm inspector evidence covers yard, parking spot, check-in time, check-out time, yard move status, yard notes, availability linkage, and Audit yard moves.
