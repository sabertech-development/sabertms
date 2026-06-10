# Carrier Factoring and Payment Profile

## Scope

Track factoring company, remittance profile, payment method, payment terms, quick pay eligibility, payment hold state, and verification state for carrier payment decisions. This profile is represented in the frontend by `CarrierPaymentProfile`, governed by `CarrierPaymentProfilePolicy`, surfaced through `carrier_payment_profile_rows`, and checked by `scripts/carriers-factoring-payment-profile-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_payment_profile_store` | Store `factoring_company`, `remittance_profile`, `payment_method`, `payment_terms`, `quick_pay_eligible`, `payment_hold_state`, `verification_state`, `accounting_workflow_links`, and `audit_state`. | `carrier_payment_profile_update_failed` | `carrier_payment_profile_update` |
| `carrier_payment_profile_permission_gate` | Permission-gate payment and banking fields so factoring, remittance, payment method, payment terms, banking profile, tax, and accounting workflow details are hidden from users without sensitive payment visibility. | `carrier_payment_profile_permission_denied` | `carrier_payment_profile_permission_denied` |
| `carrier_payment_profile_accounting_link` | Link payment profile to accounting workflows for rate approval, settlements, factoring submissions, payment runs, invoice matching, remittance, and quick pay. | `carrier_payment_profile_accounting_link_missing` | `carrier_payment_profile_accounting_linked` |
| `carrier_payment_profile_payment_hold` | Treat payment hold state as payment-sensitive evidence that blocks carrier payment runs, quick pay, factoring handoff, remittance release, and settlement approval until cleared. | `carrier_payment_profile_payment_hold_active` | `carrier_payment_profile_payment_hold_decision` |
| `carrier_payment_profile_audit` | Audit payment profile changes with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, and accounting workflow link evidence. | `carrier_payment_profile_audit_failed` | `carrier_payment_profile_audit` |

## Inspector Behavior

The Payment Profile inspector section reads the optional `CarrierPaymentProfile` envelope. Missing profiles render `No payment profile`; present profiles show factoring company, remittance, payment method, payment terms, quick pay eligibility, payment hold state, verification state, accounting workflow links, and audit state.

Sensitive values use the existing carrier sensitive profile permission model. Users without sensitive access see `Restricted` for factoring company, remittance, payment method, and payment terms. Accounting workflow link names are bounded and labelized for operator readability while payment and banking values stay permission-gated.

## Accounting Linkage

Link payment profile to accounting workflows by preserving workflow references for carrier payment runs, factoring submissions, settlements, invoice matching, remittance release, and quick pay decisions. Payment holds must prevent release into those accounting workflows until the hold clears or a documented authorized override is added by a later route-owned task.

## Audit Requirements

Audit payment profile changes with route-owned evidence for `carrier_payment_profile_update`, `carrier_payment_profile_permission_denied`, `carrier_payment_profile_accounting_linked`, `carrier_payment_profile_payment_hold_decision`, and `carrier_payment_profile_audit`. Audit evidence must preserve changed fields, actor, company, route, correlation id, idempotency key when present, reason, accounting workflow link, and redaction state without exposing raw banking, tax, credentials, provider secrets, SQL, stack traces, tokens, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-factoring-payment-profile-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
