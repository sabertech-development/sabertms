# Documents document-type acceptance gates

Documents document-type acceptance gates define production acceptance criteria for BOL, POD, rate confirmation, invoice packet, claim packet, compliance packet, carrier packet, customer packet, and LTL packet workflows. These gates rely on existing Documents upload, generation, preview, redaction, export, package, retention, permission, and smoke evidence.

Route coverage:
- `GET /api/documents`
- `POST /api/documents`
- `POST /api/documents/generate`
- `POST /api/documents/export`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/billing/packet-readiness`
- `POST /api/documents/claims/packet-readiness`
- `POST /api/documents/compliance/handoff`
- `POST /api/documents/compliance/validation-rules`
- `POST /api/documents/:id/compliance/validate`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents/:id/download`
- `GET /api/documents/:id/visibility`
- `PUT /api/documents/:id/visibility`
- `GET /api/documents/:id/quality`
- `PUT /api/documents/:id/quality`
- `GET /api/documents/:id/expiration`
- `POST /api/documents/:id/expiration`
- `GET /api/documents/:id/retention`
- `POST /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `PUT /api/documents/:id/legal-hold`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/timeline`

Required document types:
- `bol`
- `pod`
- `rate_confirmation`
- `invoice_packet`
- `claim_packet`
- `compliance_packet`
- `carrier_packet`
- `customer_packet`
- `ltl_packet`

Acceptance criteria by type:
- BOL requires upload or generation evidence, linked load or LTL order, preview, OCR/recognized code evidence where available, redaction, export/download, package inclusion, scan clean, retention, and audit.
- POD requires delivery source, linked load or LTL order, preview, download intent, customer/carrier visibility review, billing packet inclusion, claims packet inclusion where applicable, retention, and custody evidence.
- Rate confirmation requires generated or uploaded evidence, template lineage when generated, source data snapshot, preview, redaction, carrier visibility policy, package inclusion, export/download, and audit.
- Invoice packet requires billing packet readiness, required document list, invoice link, accessorial proof rules, redaction, watermarking, package order, export/download evidence, retention, and accounting permission checks.
- Claim packet requires claim id, OS&D/photo evidence, POD, BOL, inspection note, carrier notice, customer evidence, deadline state, visibility requirements, manager override evidence when used, and claims packet readiness.
- Compliance packet requires authority, insurance, W-9, compliance document validation, expiration state, compliance handoff, renewal evidence, retention, and legal hold behavior.
- Carrier packet requires carrier onboarding evidence, authority, insurance, W-9, packet order, visibility preview, export/download, and permission checks.
- Customer packet requires customer-visible documents only, omitted notes proof, redaction, watermarking, expiration, recipient scope, portal/share approval, and package export evidence.
- LTL packet requires LTL order linkage, quote/tender evidence, pickup evidence, tracking evidence, POD, accessorial proof, invoice support, package order, export/download, and audit.

Release blockers:
- Missing route documentation.
- Missing generation or upload evidence.
- Missing preview evidence.
- Missing redaction evidence.
- Missing export or download evidence.
- Missing package inclusion evidence.
- Missing permission evidence.
- Missing retention or legal hold evidence.
- Missing smoke evidence.
- Stale acceptance evidence.
- Route documentation mismatch.
- Permission failure.
- Release blocker reporting missing owner or resolution.

Every document-type gate must report pass, fail, stale evidence, missing evidence, permission failure, route documentation mismatch, and unresolved blocker state. Gate evidence must be current before scope freeze.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
