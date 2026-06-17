# Assets Event Stream

Asset event stream exposes a company-scoped, bounded stream of persisted Asset audit events for the selected Asset. This document adds `GET /api/assets/:id/events`; it adds no browser route, database migration, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

This event stream contract is documented in `docs/assets-event-stream.md`.

## Requirements

- Record assignment, status, maintenance, compliance, inspection, telematics, document, hold, reservation, damage, accident, and audit events.
- Create `GET /api/assets/:id/events`.
- Support event category filters.
- Redact sensitive event payload fields.

## Route Contract

| Route | Request fields | Response fields | Permissions | Stable errors | Audit requirements | Route dependencies |
| --- | --- | --- | --- | --- | --- | --- |
| `GET /api/assets/:id/events` | Asset id path parameter, optional `category`, optional comma-separated `categories`, and optional `limit` bounded from 1 to 100. | `AssetEventStreamResponse` with `AssetEventStreamRecord` rows, `categories`, `requested_categories`, `redacted_fields`, `bounded_by`, and `event_route`. | `assets.read` or documented read aliases. | `authentication_required`, `missing_company_scope`, `forbidden`, `database_unconfigured`, `not_found`, `asset_event_stream_category_invalid`, `asset_event_stream_query_failed`. | Read-only route does not create a mutation audit entry. Returned rows come from `asset_audit_events`, which already stores actor, route, operation, correlation id, changed fields, and redacted snapshots. | Same-company `assets`, `asset_audit_events`, `search_audit_log`, browser inspector `Event Stream`, and `GET /api/assets/:id`. |

## Category Filters

Accepted event categories are `assignment`, `status`, `maintenance`, `compliance`, `inspection`, `telematics`, `document`, `hold`, `reservation`, `damage`, `accident`, and `audit`. The endpoint accepts either `category=maintenance` or `categories=maintenance,accident,audit`; `category=all` returns the default category set.

Persisted operation names are normalized into these categories. For example, incident events are returned as `accident`, location and reefer events are returned as `telematics`, lifecycle and lock updates are returned as `status`, and export/import/duplicate/system events are returned as `audit`.

Source evidence includes `AssetEventStreamResponse`, `AssetEventStreamRecord`, `AssetEventStreamQuery`, `asset_event_stream_response`, `fetch_asset_event_stream`, `asset_event_stream_redact_payload`, and inspector `Event Stream` rows.

## Redaction

`asset_event_stream_redact_payload` applies a read-time redaction pass over `before`, `after`, `changed_fields`, and `metadata` payloads using the same sensitive-key policy as Asset audit persistence. Sensitive payload fields such as precise coordinates, location labels, provider tokens, credentials, secrets, authorization values, bank data, and cost/rate values are replaced with `[redacted]`.

Every `AssetEventStreamRecord` returns its own `redacted_fields` list, and `AssetEventStreamResponse.redacted_fields` returns the de-duplicated aggregate list so security reviewers can prove sensitive event payload fields were redacted.

## Evidence

Production evidence must include:

- `GET /api/assets/:id/events` status for an existing same-company Asset.
- `category` or `categories` filter evidence for at least `assignment`, `maintenance`, `accident`, and `audit`.
- `asset_event_stream_category_invalid` evidence for an unsupported category.
- `asset_event_stream_query_failed` evidence for database failure handling.
- A response sample showing `AssetEventStreamResponse`, `AssetEventStreamRecord`, `AssetEventStreamQuery`, `requested_categories`, `bounded_by`, `event_route`, and `redacted_fields`.
- Inspector evidence showing the `Event Stream` section with route, actor, operation, category, linked record, and redacted-field summary.

## Local Gate

Run `scripts/assets-event-stream-check.ps1` before asset production signoff. The gate validates this document, `apiroutes.md`, `docs/assets-route-documentation.md`, backend route/source terms, frontend inspector terms, and the full Assets route inventory entry.
