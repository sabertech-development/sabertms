# Shippers Lifecycle State Machine

Shipper lifecycle state machine rules define allowed transitions between onboarding, active, inactive, blocked, needs review, archived, and restored states. Blocked transitions publish the machine field `stable_error`. This document is `docs/shippers-lifecycle-state-machine.md` and adds no backend route, browser route, API route, database migration, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

Coverage is mirrored by `ShipperLifecycleTransition`, `ShipperLifecycleBlockedTransition`, `shipper_lifecycle_allowed_transitions`, and `shipper_lifecycle_blocked_transitions` in `frontend/src/pages/shippers.rs`. The local test is `shipper_lifecycle_state_machine_contract_covers_allowed_blocked_transitions_and_side_effects`, and the local gate is `scripts/shippers-lifecycle-state-machine-check.ps1`.

The lifecycle contract records allowed transitions, blocked transitions, `stable_error`, `side_effects`, operational eligibility, recovery routes, and Shippers lifecycle state machine contract passed.

## States

| State | Meaning | Operational behavior |
| --- | --- | --- |
| onboarding | Shipper setup is incomplete or being qualified before operators can rely on it for pickup workflows. | Blocked for new pickup use until required setup evidence passes. |
| active | Shipper is available for operational use when linked customers, pickup locations, contacts, pickup rules, access rules, documents, load defaults, permissions, and data-quality checks allow. | Eligible unless another blocker applies. |
| inactive | Shipper is not available for new operational use but remains visible for history and restoration review. | Blocked for new pickup, appointment, tender mapping, and New Load use. |
| blocked | Shipper has an explicit operational, compliance, customer, safety, access, duplicate, or data-quality block. | Blocked for new pickup, appointment, tender mapping, load default, and New Load use. |
| needs review | Shipper requires owner review before operators rely on its profile, linked customer, pickup rule, access rule, document, or restricted instruction data. | Eligible only for read and remediation workflows. |
| archived | Shipper is removed from active views but retained for audit, pickup history, customer links, and retention policy. | Blocked until restored and rechecked. |
| restored | Shipper has been restored from block, archive, or inactive state but still requires final active prerequisites. | Operational eligibility remains blocked until promoted to active. |

## Allowed Transitions

| From | To | Route | Required evidence | Side effects |
| --- | --- | --- | --- | --- |
| onboarding | active | `PATCH /api/shippers/:id` | Complete profile, linked customer, pickup location, contact, pickup rule, access rule, document requirement, load default, and owner review evidence. | Set active status, reopen operational eligibility, refresh data-quality state, emit `shipper_update` audit. |
| onboarding | inactive | `PATCH /api/shippers/:id` | Operator reason, owner review, and no open pickup or appointment impact. | Set inactive status, block new pickup selection, preserve onboarding evidence, emit `shipper_update` audit. |
| active | inactive | `PATCH /api/shippers/:id` | Operator reason, open-load impact review, linked customer impact review, and pickup history review. | Remove from new pickup and New Load selection, preserve history, emit `shipper_update` audit. |
| inactive | restored | `PATCH /api/shippers/:id` | Restore reason, owner review, linked customer review, no unresolved block/archive, and route-safe approval evidence. | Mark restored, keep operational eligibility blocked pending active prerequisites, emit `shipper_update` audit. |
| restored | active | `PATCH /api/shippers/:id` | Final restore reason, valid profile, active linked customer, pickup location, contact, pickup rules, access rules, documents, and no block/archive. | Set active status, reopen operational eligibility, refresh data-quality state, emit `shipper_update` audit. |
| active | blocked | `POST /api/shippers/:id/block` | Block reason, owner, effective date, review date, and operational impact. | Block new pickup, appointment, tender mapping, load default, and New Load use, create blocker evidence, emit `shipper_block` audit. |
| blocked | restored | `POST /api/shippers/:id/block/restore` | Restore reason, blocker resolution evidence, owner approval, and pickup rule review. | Clear block state, preserve block history, keep restored review pending active transition, emit `shipper_block_restore` audit. |
| active | needs review | `POST /api/shippers/:id/needs-review` | Review reason, owner, due date, data-quality trigger, pickup rule trigger, or restricted instruction trigger. | Mark needs review, create task evidence where applicable, keep remediation routes available, emit `shipper_needs_review_marked` audit. |
| needs review | active | `POST /api/shippers/:id/needs-review/complete` | Resolution, reviewer, completed data-quality checks, current pickup rules, current documents, and no remaining blocking issue. | Clear needs-review state, refresh data-quality state, emit `shipper_needs_review_completed` audit. |
| active | archived | `POST /api/shippers/:id/archive` | Archive reason, open-load impact review, linked customer retention review, pickup history review, and owner approval. | Remove from active views, block operational eligibility, preserve history and links, emit `shipper_archive` audit. |
| inactive | archived | `POST /api/shippers/:id/archive` | Archive reason, inactive state, no open operational references, and retention review. | Remove from active views, preserve history and linked records, emit `shipper_archive` audit. |
| archived | restored | `POST /api/shippers/:id/archive/restore` | Restore reason, retention review, linked customer review, route documentation review, and owner approval. | Restore visibility into review state, keep operational eligibility blocked pending active transition, emit `shipper_archive_restore` audit. |

## Blocked Transitions

| From | To | Stable error | Reason | Recovery route |
| --- | --- | --- | --- | --- |
| onboarding | active | `shipper_lifecycle_onboarding_incomplete` | Profile, linked customer, pickup location, contact, pickup rule, access rule, document, load default, or owner review prerequisite is incomplete. | `GET /api/shippers/:id/data-quality` |
| blocked | active | `shipper_lifecycle_restore_review_required` | Blocked Shippers must enter restored review before active operational eligibility. | `POST /api/shippers/:id/block/restore` |
| archived | active | `shipper_lifecycle_archived_restore_required` | Archived Shippers must be restored and rechecked before active operational eligibility. | `POST /api/shippers/:id/archive/restore` |
| needs review | archived | `shipper_lifecycle_review_completion_required` | Needs-review Shippers require resolution before archive unless a release owner approves exception evidence. | `POST /api/shippers/:id/needs-review/complete` |
| active | archived | `shipper_lifecycle_archive_requires_review` | Active Shippers require open-load, pickup history, linked customer, and retention review before archive. | `POST /api/shippers/:id/needs-review` |
| inactive | active | `shipper_lifecycle_restore_prerequisites_missing` | Inactive Shippers need restore reason, owner review, linked customer review, pickup setup, and active prerequisites before active state. | `PATCH /api/shippers/:id` |
| restored | archived | `shipper_lifecycle_restored_review_required` | Restored Shippers must either return active, inactive, or blocked before archive. | `PATCH /api/shippers/:id` |
| restored | active | `shipper_lifecycle_active_prerequisites_missing` | Restored Shippers cannot become active until profile, linked customer, pickup location, contact, pickup rule, access rule, documents, and load defaults are current. | `GET /api/shippers/:id/data-quality` |

## Side Effects

- Every allowed mutation writes route-owned audit evidence with actor, company, Shipper id, previous state, new state, route, reason, changed fields, correlation id, CSRF, idempotency, and redaction markers.
- Blocked, archived, inactive, needs review, and restored states prevent new operational eligibility until the recovery route records owner-reviewed evidence.
- Restore routes preserve historical block, archive, task, import/export, duplicate-review, linked customer, pickup history, and audit evidence instead of deleting rows.
- Needs-review states keep read and remediation routes available while preventing silent use of stale pickup, access, document, load default, or restricted instruction data.
- Blocked transition attempts must return stable errors without stack traces, raw SQL, credentials, restricted instructions, precise coordinates, private contact values, or cross-company identifiers.

## Route Coverage

Lifecycle evidence is route-backed by `GET /api/shippers`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/tasks`, and `POST /api/shippers/:id/tasks`.

The complete Shipper API inventory remains lifecycle-documentation aware in `apiroutes.md` and `docs/shippers-route-documentation.md`: `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Local Gate

Run `scripts/shippers-lifecycle-state-machine-check.ps1` before Shipper production signoff. The gate validates `docs/shippers-lifecycle-state-machine.md`, `apiroutes.md`, and frontend `ShipperLifecycleTransition` plus `ShipperLifecycleBlockedTransition` entries returned from `shipper_lifecycle_allowed_transitions` and `shipper_lifecycle_blocked_transitions`. Passing output is `Shippers lifecycle state machine contract passed.`
