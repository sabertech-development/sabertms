# Assets Hierarchy Support

Assets hierarchy support adds company-scoped linked-equipment records for tractor-trailer pairing, container-chassis pairing, dolly relationships, and parent-child equipment records. The feature is additive and is backed by `backend/migrations/0303_asset_hierarchy_support.sql`.

## Data Contract

Hierarchy rows are stored in `asset_hierarchy_relationships` with `company_name`, `asset_id`, `related_asset_id`, `relationship_type`, `relationship_label`, active state, creator/updater metadata, and timestamps. Supported `relationship_type` values are `tractor_trailer`, `container_chassis`, `dolly`, and `parent_child`.

Every relationship is scoped to the authenticated company. Self-links are rejected by the table constraint and by `validate_asset_hierarchy_update_request`. Circular relationships are rejected before mutation by `asset_hierarchy_would_create_cycle` and at the database boundary by `prevent_asset_hierarchy_cycle` through the `asset_hierarchy_cycle_guard` trigger.

## API And Inspector Contract

`GET /api/assets/:id` returns the selected Asset detail with a `hierarchy` array. `GET /api/assets/:id/hierarchy` returns only the hierarchy payload for the selected Asset. `PUT /api/assets/:id/hierarchy` replaces active hierarchy relationships for the selected Asset after same-company related-asset validation.

The Assets inspector shows a `Hierarchy` section after `Availability`. Linked assets are displayed with the relationship label, related unit number, asset type, status, and optional relationship label. Missing hierarchy renders `No linked assets` and no placeholder demo rows.

Browser route coverage includes `/assets`, `/assets?selected_id={asset_id}`, `/assets/:asset_id/audit`, and `/assets/:asset_id/setup-completeness`. API route coverage includes `GET /api/assets/:id`, `GET /api/assets/:id/hierarchy`, and `PUT /api/assets/:id/hierarchy`.

## Validation And Errors

`validate_asset_hierarchy_update_request` normalizes requested relationship types, rejects invalid UUIDs, rejects self relationships, rejects duplicate active relationships, and bounds the submitted relationship count. `asset_hierarchy_would_create_cycle` checks the proposed replacement set against existing active hierarchy edges before writes.

Stable error codes include `invalid_asset_hierarchy_related_asset`, `invalid_asset_hierarchy_self_relationship`, `invalid_asset_hierarchy_relationship_type`, `duplicate_asset_hierarchy_relationship`, `asset_hierarchy_relationship_limit_exceeded`, `asset_hierarchy_cycle_detected`, `asset_hierarchy_query_failed`, `asset_hierarchy_update_failed`, and `asset_hierarchy_audit_failed`.

## Audit

Audit hierarchy changes through `asset_hierarchy_audit_event` with operation `asset_hierarchy_update`, route `PUT /api/assets/:id/hierarchy`, record type `asset`, changed field `asset_hierarchy_relationships`, before/after hierarchy snapshots, relationship count, redaction metadata, and optional reason. Hierarchy writes also use the existing `asset_audit_events` and `search_audit_log` evidence paths.

## Release Evidence

- Confirm migration `backend/migrations/0303_asset_hierarchy_support.sql` is classified in `docs/migration-rollback-classification.md` and hashed in `docs/migration-manifest.sha256`.
- Run `scripts/assets-hierarchy-support-check.ps1`.
- Confirm the route inventory in `apiroutes.md` lists `GET /api/assets/:id/hierarchy` and `PUT /api/assets/:id/hierarchy`.
- Confirm inspector evidence covers tractor-trailer pairing, container-chassis pairing, dolly relationships, parent-child equipment records, circular relationships, and Audit hierarchy changes.
