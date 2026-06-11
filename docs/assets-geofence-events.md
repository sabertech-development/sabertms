# Asset Geofence Events

Asset geofence events are documented in `docs/assets-geofence-events.md`, checked by `scripts/assets-geofence-events-check.ps1`, stored in `asset_geofence_events`, and exposed on `GET /api/assets/:id/geofence-events` and `POST /api/assets/:id/geofence-events`.

The workflow tracks yard entry, yard exit, customer facility arrival, customer facility departure, shop arrival, and shop departure events for same-company assets. Each event records the facility type, facility id, facility name, timestamp, source, optional precise coordinates, related assignment, related load, tracking event id, and availability status.

Geofence event classification is handled by `validate_asset_geofence_event_request`. Yard events require yard facilities, customer facility events require customer facilities, and shop events require shop facilities. The event rows link geofence evidence to availability, assignments, and tracking by updating current asset location, preserving assignment and load references, and exposing tracking routes in the `Geofence Events` inspector section.

Suppress duplicate geofence events with the `asset_geofence_events` company, asset, event type, facility, and timestamp uniqueness policy. First-seen events audit `asset_geofence_event_recorded`; repeated events audit `asset_geofence_event_duplicate_suppressed` without reapplying availability changes. Audit failures surface `asset_geofence_event_audit_failed`.

This asset geofence events workflow adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
