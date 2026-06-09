# Locations Lifecycle State Machine

Location lifecycle state machine rules define allowed transitions and blocked transitions between active, inactive, blocked, needs review, archived, geocode review, and restored states. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

This document defines operational behavior for each lifecycle state, transition, audit side effect, and blocked transition.

## States

| State | Meaning | Operational behavior |
| --- | --- | --- |
| active | Location is available for operational use when permissions, geocode, appointment, access, and customer/carrier constraints allow. | Eligible unless another blocker applies. |
| inactive | Location is not available for new operational use but remains visible for history and restoration review. | Blocked for new use. |
| blocked | Location has an explicit operational, compliance, safety, duplicate, or data-quality block. | Blocked for new pickup, delivery, appointment, and geofence automation. |
| needs review | Location requires owner review before operators rely on it for dispatch, appointment, access, geofence, or linked-record workflows. | Eligible only for read and remediation workflows. |
| archived | Location is removed from active views but retained for audit, history, links, and retention policy. | Blocked until restored and rechecked. |
| geocode review | Address, geocode, timezone, coordinate, or geofence confidence requires review before location automation is trusted. | Coordinates, geofence automation, and appointment-timezone assumptions are blocked. |
| restored | Location has been restored from block/archive/inactive/geocode review but still requires final active prerequisites. | Blocked until promoted to active. |

## Allowed Transitions

| From | To | Route | Required evidence | Side effects |
| --- | --- | --- | --- | --- |
| active | inactive | `PATCH /api/locations/:id` | Operator reason, open-load impact review, linked customer/carrier impact review. | Remove from new operational selection, preserve history, emit `location_updated` audit. |
| inactive | restored | `PATCH /api/locations/:id` | Restore reason, owner review, no unresolved block/archive, route-safe approval evidence. | Mark restored, keep operational use blocked pending active prerequisites, emit `location_updated` audit. |
| restored | active | `PATCH /api/locations/:id` | Final restore reason, valid profile, no block/archive, acceptable geocode state, permissions reviewed. | Reopen operational eligibility, refresh data-quality state, emit `location_updated` audit. |
| active | blocked | `POST /api/locations/:id/block` | Block reason, owner, effective date, review date, operational impact. | Block new pickup/delivery/appointment/geofence use, create blocker evidence, emit `location_blocked` audit. |
| blocked | restored | `POST /api/locations/:id/block/restore` | Restore reason, blocker resolution evidence, approval evidence. | Clear block, preserve block history, keep restored review pending active transition, emit `location_block_restored` audit. |
| active | needs review | `POST /api/locations/:id/needs-review` | Review reason, owner, due date, data-quality or operations trigger. | Add review state, create task link where applicable, emit `location_needs_review_marked` audit. |
| needs review | active | `POST /api/locations/:id/needs-review/complete` | Resolution, reviewer, completed data-quality checks, no remaining blocking issue. | Clear review state, refresh data-quality state, emit `location_needs_review_completed` audit. |
| active | geocode review | `PATCH /api/locations/:id/address-correction` | Address/geocode issue, confidence reason, owner, route-safe provider evidence. | Mark geocode review, block coordinate/geofence automation, emit `location_address_corrected` audit. |
| geocode review | restored | `POST /api/locations/:id/geocode` | Geocode confidence, timezone validation, coordinate permission evidence, geofence review. | Update geocode state, keep restored review pending active transition, emit `location_geocode_updated` audit. |
| active | archived | `POST /api/locations/:id/archive` | Archive reason, no active open-load impact, linked-record retention review. | Remove from active views, block operational use, emit `location_archived` audit. |
| inactive | archived | `POST /api/locations/:id/archive` | Archive reason, inactive state, no open operational references, retention review. | Remove from active views, preserve history and links, emit `location_archived` audit. |
| archived | restored | `POST /api/locations/:id/archive/restore` | Restore reason, retention review, linked-record review, owner approval. | Restore visibility into review state, keep operational use blocked pending active transition, emit `location_archive_restored` audit. |

## Blocked Transitions

| From | To | Stable error | Reason | Recovery route |
| --- | --- | --- | --- | --- |
| blocked | active | `location_lifecycle_restore_review_required` | Blocked Locations must enter restored review before active operational use. | `POST /api/locations/:id/block/restore` |
| archived | active | `location_lifecycle_archived_restore_required` | Archived Locations must be restored and rechecked before active operational use. | `POST /api/locations/:id/archive/restore` |
| geocode review | active | `location_lifecycle_geocode_review_unresolved` | Geocode review cannot clear without acceptable geocode, timezone, and coordinate evidence. | `POST /api/locations/:id/geocode` |
| needs review | archived | `location_lifecycle_review_completion_required` | Needs-review Locations require resolution before archive unless a release owner approves exception evidence. | `POST /api/locations/:id/needs-review/complete` |
| active | archived | `location_lifecycle_archive_requires_review` | Active Locations require open-load and linked-record review before archive. | `POST /api/locations/:id/needs-review` |
| inactive | active | `location_lifecycle_restore_prerequisites_missing` | Inactive Locations need restore reason, owner review, and active prerequisites before active state. | `PATCH /api/locations/:id` |
| restored | archived | `location_lifecycle_restored_review_required` | Restored Locations must either return active or be explicitly blocked/inactive before archive. | `PATCH /api/locations/:id` |
| active | geocode review | `location_lifecycle_geocode_evidence_required` | Geocode review requires address/geocode evidence, confidence reason, and owner. | `PATCH /api/locations/:id/address-correction` |

## Side Effects

- Every allowed mutation writes route-owned `search_audit_log` evidence with actor, company, Location id, previous state, new state, route, reason, changed fields, correlation id, and redaction markers.
- Blocked, archived, inactive, needs review, and geocode review states prevent new operational use until the recovery route records owner-reviewed evidence.
- Geocode review blocks precise-coordinate, geofence automation, timezone-derived appointment assumptions, and map deep-link trust until geocode evidence is restored.
- Restore routes preserve historical block, archive, geocode, task, import/export, duplicate-review, and audit evidence instead of deleting rows.
- Blocked transition attempts must return stable errors without stack traces, raw SQL, credentials, restricted instructions, precise coordinates, or cross-company identifiers.

## Route Coverage

Lifecycle evidence is route-backed by `GET /api/locations?q={query}&limit={limit}`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, and `POST /api/locations/:id/tasks`.

The complete Location API inventory remains documented in `apiroutes.md` and `docs/locations-route-documentation.md`: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-lifecycle-state-machine-check.ps1` before Location production signoff. The gate validates this document, `apiroutes.md`, and backend `location_lifecycle_allowed_transitions` plus `location_lifecycle_blocked_transitions`.
