# Tracking customer visibility contract

The Tracking customer visibility contract defines which tracking data can leave internal operations and how customer-facing payloads are redacted.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Define which tracking fields customers may see for status, ETA, stop progress, delays, documents, and exceptions.

Define internal-only fields including precise coordinates, provider payloads, contacts, internal notes, cost data, audit fields, confidence scores, and override details.

## Route coverage

Customer visibility uses existing routes:

- `GET /api/loadboard/loads/tracking/customer-visibility-rules`
- `PUT /api/loadboard/loads/tracking/customer-visibility-rules`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Allowed fields include safe status, ETA, stop progress, delay summary, customer-approved documents, and customer-visible exception copy. Internal-only fields include precise coordinates, provider payloads, contacts, internal notes, cost data, audit fields, confidence scores, and override details.

## Test coverage

Tests cover customer visibility allowlists, denylists, export redaction, notification redaction, portal-ready payloads, and cross-company isolation.

Portal-ready payloads must be company-scoped, customer-scoped, permission-scoped, and free of internal-only fields. Cross-company isolation prevents customer visibility rules, payloads, exports, and notifications from leaking between companies.

## Audit

Customer visibility audit events include:

- `tracking_customer_visibility_applied`
- `tracking_customer_visibility_redacted`
- `tracking_customer_visibility_denied`

Audit summaries include actor or system source, company, load id, customer rule id, allowed fields, redacted fields, notification/export route, timestamp, and correlation id when available.
