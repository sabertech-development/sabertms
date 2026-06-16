# Asset Command/Event Boundary

Asset command/event boundary rules are documented for production in this file and checked by `scripts/assets-command-event-boundary-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/command-event-boundary`
- `PUT /api/assets/:id/command-event-boundary`
- `GET /api/assets/:id`

The workflow stores tenant-scoped command/event boundary evidence in `asset_command_event_boundaries` and surfaces `Command/Event Boundary` in the Asset inspector. It defines command route, event name, boundary type, append-only requirements, read-model-only state, command owns event state, violation blocked state, and command/event ownership. Command routes cannot fabricate read-model-only state, and append-only event ownership violations are blocked.

Stable errors include `asset_command_event_boundary_reason_required`, `asset_command_event_boundary_command_route_required`, `asset_command_event_boundary_route_invalid`, `asset_command_event_boundary_event_name_required`, `asset_command_event_boundary_type_required`, `asset_command_event_boundary_type_invalid`, `asset_command_event_boundary_owner_required`, `asset_command_event_boundary_query_failed`, `asset_command_event_boundary_update_failed`, and `asset_command_event_boundary_audit_failed`. Updates audit `asset_command_event_boundary_updated`.

This command/event boundary work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
