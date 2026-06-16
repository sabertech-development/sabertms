# Tracking Driver And Contact Masking

Tracking driver and contact masking defines role-specific visibility for people and emergency contact data across every surface that can show Tracking information.

Define role-specific visibility for driver name, driver phone, dispatcher contact, carrier contact, customer contact, facility contact, and private emergency contacts. Apply masking consistently across Tracking, Loads, Dashboard, Command Center, Search, notifications, exports, customer-visible payloads, and audit summaries.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/dashboard`
- `GET /api/search`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`

Test coverage includes each role, customer-visible redaction, carrier-visible redaction, internal visibility, export redaction, permission denial, and tenant isolation. Internal visibility is limited to users with route-appropriate Tracking, Loads, admin, or customer service permissions. Customer-visible and carrier-visible redaction must remove private emergency contacts and hide driver phone unless the current policy permits it.

Masking rules:
- Customer-visible payloads show only approved contact channels and operator-safe status.
- Carrier-visible payloads do not expose customer private contacts or facility private contacts unless explicitly allowed.
- Exports use masked columns unless the user has the required contact export permission.
- Audit summaries store redaction summaries, not raw hidden contact values.

Audit events include `tracking_contact_masking_applied`, `tracking_contact_export_redacted`, and `tracking_contact_visibility_denied`. Audit evidence must include actor, company id, load id when present, route, role, visible contact classes, masked contact classes, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
