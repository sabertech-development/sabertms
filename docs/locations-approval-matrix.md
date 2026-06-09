# Locations Approval Matrix

Location approval matrix rules route Location approvals to the correct owner and prevent unauthorized approvals. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Matrix Rules

| Rule | Location type | Risk level | Blocked state | Restricted instructions | Geofence override | Customer/carrier link change | Approver role | Owner queue | Unauthorized error | Audit operation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| standard_low_risk_clear | standard facility | low | clear | none | none | none | location operations owner | location-operations-approval | `location_approval_matrix_unauthorized_approval` | `location_approval_matrix_decision` |
| yard_or_terminal_medium_risk | yard or terminal | medium | clear | none | none | none | yard owner | location-yard-approval | `location_approval_matrix_yard_approval_required` | `location_approval_matrix_yard_decision` |
| port_or_rail_high_risk | port or rail ramp | high | clear | none | none | none | compliance owner | location-compliance-approval | `location_approval_matrix_compliance_approval_required` | `location_approval_matrix_compliance_decision` |
| blocked_state_review | any | any | blocked | any | any | any | operations owner | location-blocked-review | `location_approval_matrix_blocked_state_blocks_approval` | `location_approval_matrix_blocked_decision` |
| archived_restore_review | any | high | archived | any | any | any | operations owner | location-archive-restore-approval | `location_approval_matrix_archived_restore_required` | `location_approval_matrix_archive_decision` |
| restricted_instructions_change | any | medium | clear | changed | none | none | security owner | location-security-approval | `location_approval_matrix_restricted_instruction_approval_required` | `location_approval_matrix_restricted_instruction_decision` |
| geofence_override_review | any | medium | clear | none | override | none | integration owner | location-geofence-approval | `location_approval_matrix_geofence_override_required` | `location_approval_matrix_geofence_decision` |
| customer_link_change | any | medium | clear | none | none | customer | customer operations owner | location-customer-link-approval | `location_approval_matrix_customer_link_approval_required` | `location_approval_matrix_customer_link_decision` |
| carrier_link_change | any | medium | clear | none | none | carrier | carrier operations owner | location-carrier-link-approval | `location_approval_matrix_carrier_link_approval_required` | `location_approval_matrix_carrier_link_decision` |
| critical_risk_override | any | critical | any | any | override | customer and carrier | executive approver | location-executive-approval | `location_approval_matrix_executive_approval_required` | `location_approval_matrix_executive_decision` |

## Enforcement

- Location approvals are routed by location type, risk level, blocked state, restricted instructions, geofence override, and customer/carrier link changes.
- `GET /api/locations/:id` and `GET /api/locations/:id/risk-flags` must expose enough safe evidence for the matched rule, current approver role, owner queue, approval state, blockers, and missing evidence without exposing restricted instructions or precise coordinates.
- Mutating routes that require approval must reject unauthorized approvals with the stable error from the matched rule.
- Blocked and archived state rules block approval until restoration evidence is recorded through the block or archive restore route.
- Restricted instruction approvals must never expose raw restricted instruction values in approval evidence, browser state, route logs, metrics, or audit details.
- Geofence override approvals must include confidence, coordinate source, permission-gated coordinate evidence, and rollback or forward-fix owner before geofence automation is trusted.
- Customer and carrier link approvals must verify same-company Customer or Carrier ids and must not bypass tenant isolation, duplicate review, or blocked state evidence.
- Every approval matrix decision writes audit evidence with actor, company, Location id, approver role, owner queue, rule key, before state, after state, route, reason, idempotency key, and correlation id.
- Any approval matrix change must be reviewed before production release and audited as `location_approval_matrix_update`.

## Route Coverage

Approval matrix evidence is route-backed by `GET /api/locations?q={query}&limit={limit}`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

The complete Location API inventory remains documented in `apiroutes.md` and `docs/locations-route-documentation.md`: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-approval-matrix-check.ps1` before Location production signoff. The gate validates this document, `apiroutes.md`, and backend `location_approval_matrix_rules`.
