# Carrier Remittance and Banking Verification

## Scope

Verify remittance address, bank account reference, factoring assignment, and payment contact before a carrier payment profile can activate. This verification profile is represented in the frontend by `CarrierRemittanceBankingVerification`, governed by `CarrierRemittanceBankingVerificationPolicy`, surfaced through `carrier_remittance_banking_verification_rows`, and checked by `scripts/carriers-remittance-banking-verification-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_remittance_banking_verification_store` | Store `remittance_address_verified`, `bank_account_reference_verified`, `factoring_assignment_verified`, `payment_contact_verified`, `approval_state`, `activation_state`, `approved_by`, `approved_at`, `verification_blockers`, `verification_evidence`, and `audit_state`. | `carrier_remittance_banking_verification_update_failed` | `carrier_remittance_banking_verification_update` |
| `carrier_remittance_banking_verification_approval_gate` | Require approval before payment profile activation; activation is blocked until all verification checks are true and `approval_state=approved`. | `carrier_remittance_banking_verification_approval_required` | `carrier_remittance_banking_verification_approval_decision` |
| `carrier_remittance_banking_verification_blockers` | Surface verification blockers for missing remittance address, bank account reference, factoring assignment, payment contact, approval, evidence, or audit state. | `carrier_remittance_banking_verification_blocked` | `carrier_remittance_banking_verification_blocker_reviewed` |
| `carrier_remittance_banking_verification_permission_gate` | Permission-gate banking, remittance, factoring, payment contact, approval actor, and verification evidence values while preserving high-level verification state for operators. | `carrier_remittance_banking_verification_permission_denied` | `carrier_remittance_banking_verification_permission_denied` |
| `carrier_remittance_banking_verification_audit` | Audit verification actions with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, blockers, approval state, and activation state. | `carrier_remittance_banking_verification_audit_failed` | `carrier_remittance_banking_verification_audit` |

## Activation Gate

Payment profile activation is allowed only when `carrier_remittance_banking_activation_allowed` sees all four verification checks as true, `approval_state=approved`, and no open verification blockers. A pending, missing, rejected, or blocked approval state keeps the payment profile inactive even if individual evidence rows are present.

## Inspector Behavior

The Remittance Verification inspector section reads the optional `CarrierRemittanceBankingVerification` envelope. Missing verification renders `No remittance and banking verification`; present verification shows remittance address verification, bank account reference verification, factoring assignment verification, payment contact verification, approval, activation, approval actor, approval timestamp, blockers, evidence, and audit state.

Sensitive values use the existing carrier sensitive profile permission model. Users without sensitive access see `Restricted` for approval actor and verification evidence. Blockers are labelized and bounded so operators can resolve setup gaps without exposing raw banking, tax, credential, remittance, or payment contact values.

## Audit Requirements

Audit verification actions for `carrier_remittance_banking_verification_update`, `carrier_remittance_banking_verification_approval_decision`, `carrier_remittance_banking_verification_blocker_reviewed`, `carrier_remittance_banking_verification_permission_denied`, and `carrier_remittance_banking_verification_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, changed fields, before/after verification state, blockers, approval state, activation state, and redaction state without exposing raw bank account details, tax ids, credentials, provider secrets, SQL, stack traces, tokens, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-remittance-banking-verification-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
