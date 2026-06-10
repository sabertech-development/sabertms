# Carrier Identity Verification

## Scope

Verify MC/DOT identity, authority identity, contact identity, remittance identity, and document consistency before onboarding can clear. This identity profile is represented in the frontend by `CarrierIdentityVerification`, governed by `CarrierIdentityVerificationPolicy`, surfaced through `carrier_identity_verification_rows`, and checked by `scripts/carriers-identity-verification-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_identity_verification_store` | Store `mc_dot_identity_verified`, `authority_identity_verified`, `contact_identity_verified`, `remittance_identity_verified`, `document_consistency_verified`, `verification_state`, `override_approval_state`, `reviewed_by`, `reviewed_at`, `identity_mismatches`, and `audit_state`. | `carrier_identity_verification_update_failed` | `carrier_identity_verification_update` |
| `carrier_identity_verification_onboarding_blockers` | Surface mismatches as onboarding blockers when MC/DOT, authority, contact, remittance, or document consistency checks fail. | `carrier_identity_verification_onboarding_blocked` | `carrier_identity_verification_onboarding_checked` |
| `carrier_identity_verification_override_approval` | Require approval for identity mismatch override before onboarding can clear or assignment workflows can treat the carrier as verified. | `carrier_identity_verification_override_approval_required` | `carrier_identity_verification_override_approved` |
| `carrier_identity_verification_permission_gate` | Permission-gate sensitive reviewer and mismatch details while preserving high-level blocker state for operators. | `carrier_identity_verification_permission_denied` | `carrier_identity_verification_permission_denied` |
| `carrier_identity_verification_audit` | Audit identity verification with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, mismatches, verification state, and override approval state. | `carrier_identity_verification_audit_failed` | `carrier_identity_verification_audit` |

## Onboarding Blockers

`carrier_identity_verification_onboarding_blocked` blocks onboarding when the identity envelope is missing, when any MC/DOT identity, authority identity, contact identity, remittance identity, or document consistency check is false, or when any identity mismatch remains open. An override clears the blocker only when `override_approval_state=approved` and audit state records `carrier_identity_verification_override_approved`.

## Inspector Behavior

The Identity Verification inspector section reads the optional `CarrierIdentityVerification` envelope. Missing verification renders `No identity verification`; present verification shows MC/DOT identity, authority identity, contact identity, remittance identity, document consistency, verification state, onboarding blocker state, override state, reviewer, review timestamp, mismatches, and audit state.

Reviewer and sensitive mismatch evidence use the existing carrier sensitive profile permission model. Users without sensitive access see `Restricted` for reviewer values, while high-level mismatch labels and onboarding blocker state remain visible so onboarding cannot silently proceed with identity mismatches.

## Audit Requirements

Audit identity verification decisions for `carrier_identity_verification_update`, `carrier_identity_verification_onboarding_checked`, `carrier_identity_verification_override_approved`, `carrier_identity_verification_permission_denied`, and `carrier_identity_verification_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, before/after verification state, changed fields, mismatch list, override approval state, and redaction state without exposing raw identity documents, tax ids, bank details, credentials, SQL, stack traces, tokens, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-identity-verification-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
