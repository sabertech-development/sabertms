# Asset Lifecycle State Machine

Asset lifecycle state machine is documented for production in this file and checked by `scripts/assets-lifecycle-state-machine-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/lifecycle-state`
- `PUT /api/assets/:id/lifecycle-state`
- `GET /api/assets/:id`

The workflow stores tenant-scoped lifecycle state in `asset_lifecycle_states` and surfaces `Lifecycle State` in the Asset inspector. It defines allowed transitions between `available`, `assigned`, `in_service`, `out_of_service`, `maintenance`, `compliance_hold`, `dispatch_hold`, `retired`, and `restored`, rejects blocked transitions with `asset_lifecycle_state_transition_blocked`, documents transition side effects, computes assignment eligibility and hold side effects, and audits `asset_lifecycle_state_transitioned`.

Stable errors include `asset_lifecycle_state_required`, `asset_lifecycle_state_invalid`, `asset_lifecycle_state_transition_blocked`, `asset_lifecycle_state_transition_reason_required`, `asset_lifecycle_state_owner_required`, `asset_lifecycle_state_side_effects_too_many`, `asset_lifecycle_state_side_effect_invalid`, `asset_lifecycle_state_query_failed`, `asset_lifecycle_state_update_failed`, and `asset_lifecycle_state_audit_failed`.

This lifecycle state machine work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
