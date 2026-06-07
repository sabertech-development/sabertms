# Carriers Lifecycle State Machine

Carrier lifecycle state machine rules define allowed transitions between onboarding, active, inactive, blocked, compliance hold, insurance hold, do-not-use, archived, and restored states. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## States

| State | Meaning | Assignment behavior |
| --- | --- | --- |
| onboarding | Carrier is being qualified and cannot be assigned until prerequisites pass. | Blocked until approved. |
| active | Carrier is approved and eligible when compliance, insurance, authority, equipment, and customer restrictions allow. | Eligible unless another blocker applies. |
| inactive | Carrier is not available for assignment but can be restored after review. | Blocked. |
| blocked | Carrier has an explicit operational or compliance block. | Blocked. |
| compliance hold | Carrier has unresolved compliance evidence. | Blocked. |
| insurance hold | Carrier has missing, expired, or unverified insurance evidence. | Blocked. |
| do-not-use | Carrier is disallowed until risk/compliance leadership approves restored review. | Blocked. |
| archived | Carrier is removed from active views but retained for audit and history. | Blocked. |
| restored | Carrier has been restored from block/archive/do-not-use but still needs final active prerequisites. | Blocked until promoted to active. |

## Allowed Transitions

| From | To | Route | Required evidence | Side effects |
| --- | --- | --- | --- | --- |
| onboarding | active | `POST /api/carriers/:id/approval` | Approved packet, compliance clear, insurance clear, authority valid, payment/tracking setup, no assignment blockers. | Set approved status, clear onboarding blockers, recalculate assignment eligibility, emit `carrier_approval_decision` audit. |
| onboarding | inactive | `PATCH /api/carriers/:id` | Operator reason and no active dispatch assignment. | Set inactive, block assignment, preserve onboarding evidence, emit `carrier_update` audit. |
| active | inactive | `PATCH /api/carriers/:id` | Operator reason and open-load impact review. | Remove from assignment pools and emit `carrier_update` audit. |
| inactive | active | `POST /api/carriers/:id/restore` | Restore reason, compliance clear, insurance clear, authority valid, approval evidence. | Restore active status, recalculate assignment eligibility, emit `carrier_restore` audit. |
| active | blocked | `POST /api/carriers/:id/block` | Block reason, owner, effective date, review date. | Block assignment, create blocker evidence, emit `carrier_block` audit. |
| blocked | restored | `POST /api/carriers/:id/block/restore` | Restore reason, approval evidence, blocker resolution evidence. | Clear block, preserve block history, recalculate assignment eligibility, emit `carrier_block_restore` audit. |
| restored | active | `POST /api/carriers/:id/restore` | Final restore reason and clear compliance, insurance, authority, and onboarding evidence. | Set active status, reopen assignment eligibility, emit `carrier_restore` audit. |
| active | compliance hold | `PUT /api/carriers/:id/compliance` | Hold reason and compliance owner. | Block assignment and emit `carrier_compliance_update` audit. |
| compliance hold | active | `PUT /api/carriers/:id/compliance` | Resolved compliance evidence and authorized approval reason. | Clear compliance hold, recalculate assignment eligibility, emit `carrier_compliance_update` audit. |
| active | insurance hold | `PUT /api/carriers/:id/insurance` | Hold reason, expired or missing policy evidence, insurance owner. | Block assignment and emit `carrier_insurance_update` audit. |
| insurance hold | active | `PUT /api/carriers/:id/insurance` | Current policy evidence, certificate evidence, authorized approval reason. | Clear insurance hold, recalculate assignment eligibility, emit `carrier_insurance_update` audit. |
| active | do-not-use | `POST /api/carriers/:id/block` | Do-not-use reason, executive or compliance approval, review owner. | Block assignment until reviewed and emit `carrier_block` audit. |
| do-not-use | restored | `POST /api/carriers/:id/block/restore` | Do-not-use restore approval, risk review, compliance/insurance clearance. | Clear do-not-use into restored review and emit `carrier_block_restore` audit. |
| inactive | archived | `PATCH /api/carriers/:id` | Archive reason, no active loads, no open claims, retention review. | Remove from active views, block assignment, emit `carrier_update` audit. |
| archived | restored | `POST /api/carriers/:id/restore` | Restore reason, retention review, compliance/insurance recheck. | Set restored status, keep assignment blocked pending active transition, emit `carrier_restore` audit. |

## Blocked Transitions

| From | To | Stable error | Reason | Recovery route |
| --- | --- | --- | --- | --- |
| onboarding | active | `carrier_lifecycle_onboarding_incomplete` | Packet, approval, compliance, insurance, authority, payment, or tracking prerequisite is incomplete. | `GET /api/carriers/:id/onboarding` |
| blocked | active | `carrier_lifecycle_restore_review_required` | Blocked carriers must enter restored review before active assignment. | `POST /api/carriers/:id/block/restore` |
| do-not-use | active | `carrier_lifecycle_do_not_use_review_required` | Do-not-use carriers require risk review and restored state before active assignment. | `POST /api/carriers/:id/block/restore` |
| archived | active | `carrier_lifecycle_archived_restore_required` | Archived carriers must be restored and rechecked before active assignment. | `POST /api/carriers/:id/restore` |
| compliance hold | active | `carrier_lifecycle_compliance_hold_unresolved` | Compliance hold cannot clear without resolved compliance evidence and audit reason. | `PUT /api/carriers/:id/compliance` |
| insurance hold | active | `carrier_lifecycle_insurance_hold_unresolved` | Insurance hold cannot clear without current policy and certificate evidence. | `PUT /api/carriers/:id/insurance` |
| active | archived | `carrier_lifecycle_archive_requires_inactive` | Active carriers must be made inactive and checked for open loads or claims before archive. | `PATCH /api/carriers/:id` |
| inactive | active | `carrier_lifecycle_active_prerequisites_missing` | Inactive carriers need restore reason plus clear compliance, insurance, authority, and approval evidence. | `POST /api/carriers/:id/restore` |

## Route Coverage

Lifecycle evidence is route-backed by `GET /api/carriers`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/tasks`, and `POST /api/carriers/:id/tasks`. Full carrier route inventory stays in `apiroutes.md` and `docs/carriers-route-documentation.md`.

## Local Gate

Run `scripts/carriers-lifecycle-state-machine-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, and frontend `carrier_lifecycle_allowed_transitions` plus `carrier_lifecycle_blocked_transitions`.
