# Carrier Privacy And Security Review

## Scope

Carrier privacy and security review verifies protected carrier data before production release. Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields, verify field-level redaction and export redaction, verify audit logs do not expose secrets or restricted values, and require signoff before production release.

The review is represented in the frontend by `CarrierPrivacySecurityReviewPolicy` and `CarrierPrivacySecurityReviewCheck`, checked by `carrier_privacy_security_review_policies`, surfaced by `carrier_privacy_security_review_rows`, and verified by `scripts/carriers-privacy-security-review-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_privacy_security_restricted_fields_review` | Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields. | `carrier_privacy_security_restricted_field_review_missing` | `carrier_privacy_security_fields_reviewed` |
| `carrier_privacy_security_field_redaction` | Verify field-level redaction and export redaction. | `carrier_privacy_security_field_redaction_missing` | `carrier_privacy_security_field_redaction_reviewed` |
| `carrier_privacy_security_export_redaction` | Verify export route redaction, row caps, company scope, permission evidence, and sanitized audit evidence. | `carrier_privacy_security_export_redaction_missing` | `carrier_privacy_security_export_redaction_reviewed` |
| `carrier_privacy_security_audit_secret_safety` | Verify audit logs do not expose secrets or restricted values. | `carrier_privacy_security_audit_secret_leak` | `carrier_privacy_security_audit_logs_reviewed` |
| `carrier_privacy_security_production_signoff` | Require signoff before production release. | `carrier_privacy_security_signoff_missing` | `carrier_privacy_security_production_signoff_recorded` |
| `carrier_privacy_security_route_impact` | Document route impact for every carrier privacy and security review check. | `carrier_privacy_security_route_impact_missing` | `carrier_privacy_security_route_impact_documented` |

## Required Checks

1. `tax field review`
   - Review tax identifiers, W-9 document state, EIN/TIN references, tax classification, and tax document metadata.
   - Verify field-level redaction and export redaction for tax fields.
   - Verify audit logs do not expose raw tax values.
   - Require finance owner and security owner signoff before production release.

2. `banking and remittance review`
   - Review bank account references, routing references, factoring assignments, remittance values, payment contacts, and quick-pay state.
   - Verify field-level redaction and export redaction for banking and remittance values.
   - Verify audit logs do not expose raw banking, routing, factoring, remittance, or payment contact values.
   - Require finance owner, accounting owner, and security owner signoff before production release.

3. `contact redaction review`
   - Review private contact values, after-hours phone, dispatch email, owner phone, do-not-contact reason, and credential references.
   - Verify field-level redaction and export redaction for private contact values.
   - Verify audit logs do not expose private contact values or credential references.
   - Require operations owner and security owner signoff before production release.

4. `fraud, claim, incident, and risk-note review`
   - Review fraud score, fraud reason, identity mismatch, claim strategy, incident sensitive detail, risk note, and legal note fields.
   - Verify field-level redaction and export redaction for investigative and legal values.
   - Verify audit logs do not expose restricted investigation notes or cross-company data.
   - Require security owner, claims owner, compliance owner, and release owner signoff before production release.

5. `rate and document redaction review`
   - Review rate amount, accessorial amount, rate notes, document contents, restricted document metadata, insurance documents, and compliance documents.
   - Verify field-level redaction and export redaction for rate and document values.
   - Verify audit logs do not expose raw document contents or unauthorized rate values.
   - Require finance owner, compliance owner, document owner, and security owner signoff before production release.

6. `export redaction review`
   - Verify `GET /api/carriers/export` is permissioned, company-scoped, capped, filter-audited, and redacted.
   - Verify export evidence includes `redacted_fields`, row count, selected ids hash, permission set, actor, route, and correlation id.
   - Verify audit logs do not store raw export bodies.
   - Require finance owner and security owner signoff before production release.

7. `audit log secret safety`
   - Verify carrier mutation, import, export, task, approval, block, restore, duplicate review, merge, claims, and incidents audit logs do not expose secrets or restricted values.
   - Restricted audit values include secrets, tokens, credentials, raw tax values, raw banking values, restricted notes, provider payloads, raw export bodies, and document contents.
   - Require security owner and audit owner signoff before production release.

8. `production security signoff`
   - Require signoff before production release from security owner, compliance owner, finance owner, operations owner, and release owner.
   - Evidence must include restricted field review, field redaction, export redaction, audit log secrecy, route impact, manual QA, unresolved gaps, owner, reviewed_at, and approve or block decision.
   - Blocks release while any privacy/security gap remains unaccepted.

## Evidence Store

Document privacy and security review evidence in the production evidence packet. Evidence must include route, role, permission set, redacted fields, restricted field classes, export row count, active filters, selected ids hash when applicable, audit operation, stable error, owner, reviewer, reviewed_at, unresolved gaps, and approve or block decision.

Evidence must not include secrets, tokens, credentials, raw tax identifiers, raw banking values, raw remittance values, private contact values, unrestricted fraud values, claim strategy, incident sensitive details, risk notes, legal notes, raw rates, raw document contents, raw provider payloads, raw export bodies, or cross-company data.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-privacy-security-review-check.ps1` to verify the source contract, documentation contract, protected fields, redaction rules, audit safety rules, production signoff, and route inventory remain aligned.
