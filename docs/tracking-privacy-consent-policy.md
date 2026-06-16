# Tracking privacy and consent policy

The Tracking privacy and consent policy protects driver location, precise coordinates, contacts, provider payloads, and privacy-sensitive audit evidence.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Track driver/location consent, coordinate masking, retention windows, restricted coordinate handling, provider data limits, and privacy-safe audit summaries.

Prevent unauthorized access to precise location, contact data, consent records, and provider payloads.

## Route coverage

Privacy and consent use existing routes:

- `GET /api/loadboard/loads/tracking/privacy-policy`
- `PUT /api/loadboard/loads/tracking/privacy-policy`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`

Consent records determine whether precise coordinates can be stored, displayed, exported, or sent to customer-visible payloads. Coordinate masking falls back to city/state, facility label, route segment, or unavailable copy when access is restricted.

## Test coverage

Tests cover consent checks, coordinate masking, restricted coordinate access, retention behavior, permission denial, and audit events.

Retention behavior follows company policy, customer policy, legal hold, dispute evidence, and privacy policy. Provider data limits prevent storing or exporting raw provider payloads beyond the approved evidence summary.

## Audit

Privacy audit events include:

- `tracking_privacy_consent_checked`
- `tracking_privacy_coordinate_masked`
- `tracking_privacy_access_denied`

Audit summaries include actor or system source, company, load id, consent decision, coordinate precision, retention policy, provider data limit, redaction state, timestamp, and correlation id when available.
